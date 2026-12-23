//! Пересчёт абсолютной геометрии поля из anchor/scale/offset.
//!
//! Одна ответственность: `anchor + scale + offset + base_* + parent_rect`
//! → `x/y/w/h`. Дальше всё (`render`, `hit_test`, `handle_*`, `event.rs`)
//! видит уже абсолютные `x/y/w/h` и ничего не знает про привязки.
//!
//! Два режима:
//! - `anchor_state == None` (или `anchor == None`) — поле абсолютное:
//!   `x/y/w/h` не трогаем, только рекурсия в детей с `parent_rect = self.rect()`.
//!   Это сохраняет обратную совместимость (`Field::new(x,y,w,h)` как раньше).
//! - `anchor_state == Some` и `anchor == Some(a)` — вычисляем `x/y/w/h`
//!   из `a`, `scale`, `offset`, `base_*` и `parent_rect`, затем рекурсия.
//!
//! `base_parent_w/h` фиксируются ОДИН РАЗ при первом `layout` (или явно
//! через `set_base_parent`). Если `base_parent_w/h == 0` — фиксируем
//! текущий `parent_rect` как базу. Так `scale` работает от исходного
//! размера родителя, а не от предыдущего кадра.
//!
//! **Важно:** `parent_rect` для детей — это ВСЕГДА локальный `(0,0,w,h)`
//! родителя, а не `self.rect()` (который для корня содержит экранные x/y).

use crate::geometry::Rect;

use super::anchor::{
    anchor_point, anchored_origin, offset_px, scaled_size,
};
use super::Field;

impl Field {
    /// Пересчитать абсолютную геометрию поля и всех потомков.
    ///
    /// `parent_rect` — прямоугольник родителя в его собственных
    /// координатах. Для корневого поля (`Root`/`Popup`) передавай
    /// `Rect::new(0, 0, w, h)` — корень не зависит от экранных x/y.
    pub fn layout(&mut self, parent_rect: Rect) {
        self.layout_self(parent_rect);
        self.layout_children();
    }

    /// Вычислить только свою геометрию (без рекурсии).
    fn layout_self(&mut self, parent_rect: Rect) {
        // Берём anchor_state. Если его нет или anchor == None — абсолютный режим.
        let Some(state) = self.anchor_state.as_ref() else {
            return;
        };
        let Some(anchor) = state.anchor else {
            return;
        };

        // Клонируем нужные поля, чтобы не держать borrow на self.anchor_state
        // во время записи в self.x/y/w/h.
        let scale = state.scale;
        let offset_x = state.offset_x;
        let offset_y = state.offset_y;
        let mut base_w = state.base_w;
        let mut base_h = state.base_h;
        let mut base_parent_w = state.base_parent_w;
        let mut base_parent_h = state.base_parent_h;

        // 1. База родителя. Если не задана явно — фиксируем текущий
        //    parent_rect ОДИН РАЗ. Дальше scale считается от него.
        if base_parent_w <= 0 || base_parent_h <= 0 {
            base_parent_w = parent_rect.w.max(1);
            base_parent_h = parent_rect.h.max(1);
        }

        // 2. База ребёнка. Если ещё не задана (== 0) — берём текущий w/h.
        if base_w <= 0 || base_h <= 0 {
            base_w = self.w.max(1);
            base_h = self.h.max(1);
        }

        // 3. Масштабированный размер.
        let (new_w, new_h) = scaled_size(
            base_w,
            base_h,
            base_parent_w,
            base_parent_h,
            parent_rect.w,
            parent_rect.h,
            scale,
        );

        // 4. Якорная точка родителя + offset.
        let (ax, ay) = anchor_point(parent_rect, anchor.h, anchor.v);
        let (dx, dy) = offset_px(offset_x, offset_y, parent_rect.w, parent_rect.h);

        // 5. Позиция левого-верхнего угла из якоря + размера.
        let (new_x, new_y) = anchored_origin(
            ax, ay, new_w, new_h, anchor.h, anchor.v, dx, dy,
        );

        // 6. Записываем base_* обратно (если они были 0).
        if let Some(s) = self.anchor_state.as_mut() {
            s.base_w = base_w;
            s.base_h = base_h;
            s.base_parent_w = base_parent_w;
            s.base_parent_h = base_parent_h;
        }

        // 7. Применить. Если размер изменился — пересоздать буфер
        //    (только для Root/Popup, у Child `window == None`).
        let size_changed = self.w != new_w || self.h != new_h;
        let pos_changed = self.x != new_x || self.y != new_y;

        if size_changed || pos_changed {
            self.x = new_x;
            self.y = new_y;
            self.w = new_w;
            self.h = new_h;
            if size_changed {
                self.resize_buffer();
            }
            self.dirty = true;
        }
    }

    /// Рекурсивно разложить детей относительно **локального** rect (0,0,w,h).
    ///
    /// **ВАЖНО:** дети позиционируются внутри родителя, а не на экране,
    /// поэтому parent_rect = (0, 0, self.w, self.h), а не self.rect()
    /// (который для корня содержит экранные x/y).
    pub(crate) fn layout_children(&mut self) {
        let local_rect = Rect::new(0, 0, self.w, self.h);
        for child in &mut self.children {
            child.layout(local_rect);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::anchor::{Anchor, HAlign, OffsetX, OffsetY, Scale, VAlign};
    use crate::field::Field;

    fn field_at(x: i32, y: i32, w: i32, h: i32) -> Field {
        Field::new(x, y, w, h)
    }

    #[test]
    fn no_anchor_keeps_absolute() {
        let mut f = field_at(10, 20, 30, 40);
        f.layout(Rect::new(0, 0, 100, 100));
        assert_eq!((f.x, f.y, f.w, f.h), (10, 20, 30, 40));
    }

    #[test]
    fn top_left_keeps_position() {
        let mut f = field_at(0, 0, 30, 40);
        f.set_anchor(Anchor::TOP_LEFT);
        f.layout(Rect::new(5, 7, 100, 100));
        assert_eq!((f.x, f.y), (5, 7));
        assert_eq!((f.w, f.h), (30, 40));
    }

    #[test]
    fn bottom_right_pins_corner() {
        let mut f = field_at(0, 0, 30, 40);
        f.set_anchor(Anchor::BOTTOM_RIGHT);
        f.layout(Rect::new(0, 0, 100, 100));
        assert_eq!((f.x, f.y), (70, 60));
    }

    #[test]
    fn center_pins_center() {
        let mut f = field_at(0, 0, 20, 20);
        f.set_anchor(Anchor::CENTER);
        f.layout(Rect::new(0, 0, 100, 100));
        assert_eq!((f.x, f.y), (40, 40));
    }

    #[test]
    fn scale_h_stretches_with_parent() {
        let mut f = field_at(0, 0, 50, 10);
        f.set_anchor(Anchor::TOP_LEFT);
        f.set_scale_h(true);
        f.layout(Rect::new(0, 0, 100, 100));
        assert_eq!(f.w, 50);
        f.layout(Rect::new(0, 0, 200, 100));
        assert_eq!(f.w, 100);
        assert_eq!(f.h, 10);
    }

    #[test]
    fn scale_both() {
        let mut f = field_at(0, 0, 50, 50);
        f.set_anchor(Anchor::TOP_LEFT);
        f.set_scale(Scale::BOTH);
        f.layout(Rect::new(0, 0, 100, 100));
        assert_eq!((f.w, f.h), (50, 50));
        f.layout(Rect::new(0, 0, 200, 200));
        assert_eq!((f.w, f.h), (100, 100));
    }

    #[test]
    fn offset_px_from_anchor() {
        let mut f = field_at(0, 0, 20, 20);
        f.set_anchor(Anchor::TOP_LEFT);
        f.set_offset_x(OffsetX::Px(5));
        f.set_offset_y(OffsetY::Px(7));
        f.layout(Rect::new(0, 0, 100, 100));
        assert_eq!((f.x, f.y), (5, 7));
    }

    #[test]
    fn offset_frac_scales_with_parent() {
        let mut f = field_at(0, 0, 20, 20);
        f.set_anchor(Anchor::TOP_LEFT);
        f.set_offset_x(OffsetX::Frac(0.1));
        f.layout(Rect::new(0, 0, 100, 100));
        assert_eq!(f.x, 10);
        f.layout(Rect::new(0, 0, 200, 100));
        assert_eq!(f.x, 20);
    }

    #[test]
    fn anchor_with_h_center() {
        let mut f = field_at(0, 0, 20, 20);
        f.set_anchor(Anchor::new(HAlign::Center, VAlign::Top));
        f.layout(Rect::new(0, 0, 100, 100));
        assert_eq!((f.x, f.y), (40, 0));
    }

    #[test]
    fn idempotent() {
        let mut f = field_at(0, 0, 20, 20);
        f.set_anchor(Anchor::CENTER);
        f.layout(Rect::new(0, 0, 100, 100));
        let before = (f.x, f.y, f.w, f.h, f.dirty);
        f.layout(Rect::new(0, 0, 100, 100));
        let after = (f.x, f.y, f.w, f.h, f.dirty);
        assert_eq!(before, after);
    }

    #[test]
    fn child_layout_recursive() {
        let mut parent = field_at(0, 0, 100, 100);
        parent.set_anchor(Anchor::TOP_LEFT);
        let mut child = field_at(0, 0, 20, 20);
        child.set_anchor(Anchor::BOTTOM_RIGHT);
        parent.add_child(child);
        parent.layout(Rect::new(0, 0, 100, 100));
        let c = parent.child(0).unwrap();
        assert_eq!((c.x, c.y), (80, 80));
    }
}