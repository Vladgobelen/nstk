//! Состояние привязки: anchor / scale / offset / base_*.
//!
//! Одна ответственность: хранить всё, что нужно `layout_self` для
//! пересчёта абсолютной геометрии из привязки. Никаких `x/y/w/h` —
//! они остаются в `Field` (горячие). Никакой логики — она в `layout.rs`
//! и `anchor.rs`.
//!
//! Вынесено из `Field` в `Option<Box<AnchorState>>`, потому что у
//! большинства `Child` привязки нет (`None` = 8 байт вместо ~50).
//! Если `anchor_state == None` — поле позиционируется абсолютно
//! (`x/y` как есть), `layout` для него no-op. Это сохраняет обратную
//! совместимость.

use crate::field::anchor::{Anchor, OffsetX, OffsetY, Scale};

/// Состояние привязки.
pub struct AnchorState {
    /// Куда привязано: 9 позиций 3×3. `None` — абсолютное
    /// позиционирование (поле не двигается при `layout`).
    pub anchor: Option<Anchor>,
    /// Масштабировать ли размер вместе с родителем (по осям + aspect).
    pub scale: Scale,
    /// Смещение по X от якоря: `Px(i32)` или `Frac(f32)`.
    pub offset_x: OffsetX,
    /// Смещение по Y от якоря.
    pub offset_y: OffsetY,
    /// Базовый размер ребёнка (ширина) для масштабирования.
    pub base_w: i32,
    /// Базовый размер ребёнка (высота).
    pub base_h: i32,
    /// Базовый размер родителя (ширина), фиксируется при первом `layout`.
    pub base_parent_w: i32,
    /// Базовый размер родителя (высота).
    pub base_parent_h: i32,
}

impl Default for AnchorState {
    fn default() -> Self {
        Self {
            anchor: None,
            scale: Scale::NONE,
            offset_x: OffsetX::Px(0),
            offset_y: OffsetY::Px(0),
            base_w: 0,
            base_h: 0,
            base_parent_w: 0,
            base_parent_h: 0,
        }
    }
}

impl AnchorState {
    /// Создать с текущим размером как базовым.
    pub fn new(base_w: i32, base_h: i32) -> Self {
        Self {
            base_w: base_w.max(1),
            base_h: base_h.max(1),
            ..Default::default()
        }
    }

    /// Есть ли привязка (anchor задан). Если `false` — поле абсолютное.
    pub fn has_anchor(&self) -> bool {
        self.anchor.is_some()
    }
}