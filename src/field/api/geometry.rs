//! API геометрии.

use crate::field::Field;
use crate::geometry::Rect;

impl Field {
    pub fn set_position(&mut self, x: i32, y: i32) {
        if self.has_anchor() {
            self.set_offset_px(x, y);
            return;
        }

        let (mut nx, mut ny) = (x, y);

        if self.clamp_to_screen {
            if let Some(x11) = self.x11.as_ref() {
                let (sw, sh) = x11.screen_size();
                let (sw, sh) = (sw as i32, sh as i32);
                let max_x = (sw - self.w).max(0);
                let max_y = (sh - self.h).max(0);
                nx = nx.clamp(0, max_x);
                ny = ny.clamp(0, max_y);
            }
        }

        if self.x != nx || self.y != ny {
            self.x = nx;
            self.y = ny;
            self.dirty = true;
            let _ = self.apply_geometry();
        }
    }

    pub fn set_size(&mut self, w: i32, h: i32) {
        let w = w.max(1);
        let h = h.max(1);
        if self.has_anchor() {
            self.set_base_size(w, h);
            return;
        }
        if self.w != w || self.h != h {
            self.w = w;
            self.h = h;
            self.resize_buffer();
            self.dirty = true;
            let _ = self.apply_geometry();
        }
    }

    pub fn set_rect(&mut self, rect: Rect) {
        self.set_position(rect.x, rect.y);
        self.set_size(rect.w, rect.h);
    }

    pub fn set_draggable(&mut self, draggable: bool) {
        if self.draggable != draggable {
            self.draggable = draggable;
            self.dirty = true;
        }
    }

    pub fn set_drag_button(&mut self, button: u8) {
        if self.drag_button != button {
            self.drag_button = button;
            self.dirty = true;
        }
    }
}
