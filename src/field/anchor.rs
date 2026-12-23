//! Привязка поля к родителю и масштабирование.
//!
//! Два ортогональных понятия:
//! - `Anchor` — КУДА привязан ребёнок (9 позиций 3×3: углы, стороны, центр).
//! - `Scale` — масштабируется ли РАЗМЕР ребёнка вместе с родителем (по осям).
//!
//! Плюс `OffsetX`/`OffsetY` — смещение от якорной точки (`Px` или `Frac`).
//!
//! Если `anchor: None` — поле позиционируется абсолютно (`x/y` как есть),
//! `layout` для него no-op. Это сохраняет обратную совместимость.

use crate::geometry::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HAlign { Left, Center, Right }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VAlign { Top, Middle, Bottom }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    pub h: HAlign,
    pub v: VAlign,
}

impl Anchor {
    pub const TOP_LEFT:     Anchor = Anchor { h: HAlign::Left,   v: VAlign::Top };
    pub const TOP_CENTER:   Anchor = Anchor { h: HAlign::Center, v: VAlign::Top };
    pub const TOP_RIGHT:    Anchor = Anchor { h: HAlign::Right,  v: VAlign::Top };
    pub const CENTER_LEFT:  Anchor = Anchor { h: HAlign::Left,   v: VAlign::Middle };
    pub const CENTER:       Anchor = Anchor { h: HAlign::Center, v: VAlign::Middle };
    pub const CENTER_RIGHT: Anchor = Anchor { h: HAlign::Right,  v: VAlign::Middle };
    pub const BOTTOM_LEFT:  Anchor = Anchor { h: HAlign::Left,   v: VAlign::Bottom };
    pub const BOTTOM_CENTER:Anchor = Anchor { h: HAlign::Center, v: VAlign::Bottom };
    pub const BOTTOM_RIGHT: Anchor = Anchor { h: HAlign::Right,  v: VAlign::Bottom };

    pub fn new(h: HAlign, v: VAlign) -> Self {
        Self { h, v }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scale {
    pub h: bool,
    pub v: bool,
    /// Сохранять пропорции: если true, h и v масштабируются на ОДИН
    /// коэффициент, чтобы элемент не искажался.
    /// Берётся MAX(fx, fy), чтобы объект рос при растягивании окна.
    pub aspect: bool,
}

impl Scale {
    pub const NONE:   Scale = Scale { h: false, v: false, aspect: false };
    pub const H:      Scale = Scale { h: true,  v: false, aspect: false };
    pub const V:      Scale = Scale { h: false, v: true,  aspect: false };
    pub const BOTH:   Scale = Scale { h: true,  v: true,  aspect: false };
    pub const ASPECT: Scale = Scale { h: true,  v: true,  aspect: true  };

    pub fn new(h: bool, v: bool) -> Self {
        Self { h, v, aspect: false }
    }
}

impl Default for Scale {
    fn default() -> Self {
        Scale::NONE
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OffsetX {
    Px(i32),
    Frac(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OffsetY {
    Px(i32),
    Frac(f32),
}

impl Default for OffsetX {
    fn default() -> Self { OffsetX::Px(0) }
}

impl Default for OffsetY {
    fn default() -> Self { OffsetY::Px(0) }
}

pub fn anchor_point(parent: Rect, h: HAlign, v: VAlign) -> (i32, i32) {
    let ax = match h {
        HAlign::Left   => parent.x,
        HAlign::Center => parent.x + parent.w / 2,
        HAlign::Right  => parent.x + parent.w,
    };
    let ay = match v {
        VAlign::Top    => parent.y,
        VAlign::Middle => parent.y + parent.h / 2,
        VAlign::Bottom => parent.y + parent.h,
    };
    (ax, ay)
}

pub fn offset_px(ox: OffsetX, oy: OffsetY, parent_w: i32, parent_h: i32) -> (i32, i32) {
    let dx = match ox {
        OffsetX::Px(p)   => p,
        OffsetX::Frac(f) => (parent_w as f32 * f).round() as i32,
    };
    let dy = match oy {
        OffsetY::Px(p)   => p,
        OffsetY::Frac(f) => (parent_h as f32 * f).round() as i32,
    };
    (dx, dy)
}

pub fn anchored_origin(
    ax: i32, ay: i32,
    w: i32, h: i32,
    h_align: HAlign, v_align: VAlign,
    dx: i32, dy: i32,
) -> (i32, i32) {
    let x = match h_align {
        HAlign::Left   => ax + dx,
        HAlign::Center => ax - w / 2 + dx,
        HAlign::Right  => ax - w + dx,
    };
    let y = match v_align {
        VAlign::Top    => ay + dy,
        VAlign::Middle => ay - h / 2 + dy,
        VAlign::Bottom => ay - h + dy,
    };
    (x, y)
}

/// Вычислить размер ребёнка с учётом масштабирования.
///
/// Если `scale.aspect == true`, обе оси масштабируются на **максимальный**
/// коэффициент изменения родителя (fx.max(fy)), чтобы объект рос при
/// растягивании окна и сохранял пропорции.
pub fn scaled_size(
    base_w: i32, base_h: i32,
    base_parent_w: i32, base_parent_h: i32,
    parent_w: i32, parent_h: i32,
    scale: Scale,
) -> (i32, i32) {
    if scale.aspect && base_parent_w > 0 && base_parent_h > 0 {
        let fx = parent_w as f32 / base_parent_w as f32;
        let fy = parent_h as f32 / base_parent_h as f32;
        
        // БЕРЁМ МАКСИМУМ, чтобы ASPECT-объекты росли вместе с окном.
        let f = fx.max(fy);
        
        let w = (base_w as f32 * f).round() as i32;
        let h = (base_h as f32 * f).round() as i32;
        (w.max(1), h.max(1))
    } else {
        let w = if scale.h && base_parent_w > 0 {
            ((base_w as f32) * (parent_w as f32) / (base_parent_w as f32)).round() as i32
        } else {
            base_w
        };
        let h = if scale.v && base_parent_h > 0 {
            ((base_h as f32) * (parent_h as f32) / (base_parent_h as f32)).round() as i32
        } else {
            base_h
        };
        (w.max(1), h.max(1))
    }
}