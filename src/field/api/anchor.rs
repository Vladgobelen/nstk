//! API привязки (anchor / scale / offset).
//!
//! Все сеттеры работают через `self.anchor_state.get_or_insert_with(...)` —
//! состояние привязки создаётся лениво, при первом `set_anchor`/`set_scale`/
//! `set_offset_*`. Если привязки нет, `self.anchor_state == None`,
//! и `Field` весит на ~42 байта меньше (и `layout` для него no-op).
//!
//! - `set_anchor(Anchor)`, `set_anchor_h`, `set_anchor_v`, `clear_anchor`.
//! - `set_scale(Scale)`, `set_scale_h`, `set_scale_v`, `set_scale_aspect`.
//! - `set_offset_px(dx, dy)`, `set_offset_frac(fx, fy)`,
//!   `set_offset_x`, `set_offset_y`.
//! - `set_base_size(w, h)`, `set_base_parent(w, h)`.
//! - `anchor()`, `scale()`, `has_anchor()` — чтение.

use crate::field::anchor::{Anchor, HAlign, OffsetX, OffsetY, Scale, VAlign};
use crate::field::Field;

impl Field {
    // ---- anchor ----

    pub fn set_anchor(&mut self, anchor: Anchor) {
        let s = self.anchor_state_mut();
        if s.anchor != Some(anchor) {
            s.anchor = Some(anchor);
            self.dirty = true;
        }
    }

    pub fn set_anchor_h(&mut self, h: HAlign) {
        let v = self
            .anchor_state_ref()
            .and_then(|s| s.anchor)
            .map(|a| a.v)
            .unwrap_or(VAlign::Top);
        self.set_anchor(Anchor::new(h, v));
    }

    pub fn set_anchor_v(&mut self, v: VAlign) {
        let h = self
            .anchor_state_ref()
            .and_then(|s| s.anchor)
            .map(|a| a.h)
            .unwrap_or(HAlign::Left);
        self.set_anchor(Anchor::new(h, v));
    }

    pub fn clear_anchor(&mut self) {
        if let Some(s) = self.anchor_state.as_mut() {
            if s.anchor.is_some() {
                s.anchor = None;
                self.dirty = true;
            }
        }
    }

    pub fn anchor(&self) -> Option<Anchor> {
        self.anchor_state_ref().and_then(|s| s.anchor)
    }

    pub fn has_anchor(&self) -> bool {
        self.anchor_state_ref().map(|s| s.anchor.is_some()).unwrap_or(false)
    }

    // ---- scale ----

    pub fn set_scale(&mut self, scale: Scale) {
        let s = self.anchor_state_mut();
        if s.scale != scale {
            s.scale = scale;
            self.dirty = true;
        }
    }

    pub fn set_scale_h(&mut self, on: bool) {
        let s = self.anchor_state_mut();
        if s.scale.h != on {
            s.scale.h = on;
            self.dirty = true;
        }
    }

    pub fn set_scale_v(&mut self, on: bool) {
        let s = self.anchor_state_mut();
        if s.scale.v != on {
            s.scale.v = on;
            self.dirty = true;
        }
    }

    pub fn set_scale_aspect(&mut self, on: bool) {
        let s = self.anchor_state_mut();
        if s.scale.aspect != on {
            s.scale.aspect = on;
            if on {
                s.scale.h = true;
                s.scale.v = true;
            }
            self.dirty = true;
        }
    }

    pub fn scale(&self) -> Scale {
        self.anchor_state_ref().map(|s| s.scale).unwrap_or(Scale::NONE)
    }

    // ---- offset ----

    pub fn set_offset_px(&mut self, dx: i32, dy: i32) {
        let ox = OffsetX::Px(dx);
        let oy = OffsetY::Px(dy);
        let s = self.anchor_state_mut();
        if s.offset_x != ox || s.offset_y != oy {
            s.offset_x = ox;
            s.offset_y = oy;
            self.dirty = true;
        }
    }

    pub fn set_offset_frac(&mut self, fx: f32, fy: f32) {
        let ox = OffsetX::Frac(fx);
        let oy = OffsetY::Frac(fy);
        let s = self.anchor_state_mut();
        if s.offset_x != ox || s.offset_y != oy {
            s.offset_x = ox;
            s.offset_y = oy;
            self.dirty = true;
        }
    }

    pub fn set_offset_x(&mut self, ox: OffsetX) {
        let s = self.anchor_state_mut();
        if s.offset_x != ox {
            s.offset_x = ox;
            self.dirty = true;
        }
    }

    pub fn set_offset_y(&mut self, oy: OffsetY) {
        let s = self.anchor_state_mut();
        if s.offset_y != oy {
            s.offset_y = oy;
            self.dirty = true;
        }
    }

    // ---- base_* ----

    pub fn set_base_size(&mut self, w: i32, h: i32) {
        let w = w.max(1);
        let h = h.max(1);
        let s = self.anchor_state_mut();
        if s.base_w != w || s.base_h != h {
            s.base_w = w;
            s.base_h = h;
            self.dirty = true;
        }
    }

    pub fn set_base_parent(&mut self, w: i32, h: i32) {
        let w = w.max(1);
        let h = h.max(1);
        let s = self.anchor_state_mut();
        if s.base_parent_w != w || s.base_parent_h != h {
            s.base_parent_w = w;
            s.base_parent_h = h;
            self.dirty = true;
        }
    }
}