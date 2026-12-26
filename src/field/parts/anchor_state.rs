//! Состояние привязки: anchor / scale / offset / base_*.

use crate::field::anchor::{Anchor, OffsetX, OffsetY, Scale};

/// Состояние привязки.
pub struct AnchorState {
    pub anchor: Option<Anchor>,
    pub scale: Scale,
    pub offset_x: OffsetX,
    pub offset_y: OffsetY,
    pub base_w: i32,
    pub base_h: i32,
    pub base_parent_w: i32,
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
