//! Нажатие кнопки мыши, перетаскивание (`drag`) и отпускание кнопки для `Field`.

use super::super::{Field, Theme};
use super::local_hit;

impl Field {
    pub fn handle_press(&mut self, x: i32, y: i32, button: u8) -> bool {
        let is_allowed = !self.drag_lock.get();

        for i in self.children_by_layer_desc() {
            let child = &mut self.children[i];
            let lx = x - child.x;
            let ly = y - child.y;
            if local_hit(child, lx, ly) && child.handle_press(lx, ly, button) {
                return true;
            }
        }

        if !local_hit(self, x, y) {
            return false;
        }

        self.pressed = true;
        self.dirty = true;

        if self.draggable && is_allowed && button == self.drag_button {
            self.dragging = true;
            self.drag_start_pos = (self.x, self.y);
            self.drag_offset = (x, y);
            return true;
        }

        false
    }

    pub fn handle_motion(&mut self, dx: i32, dy: i32, cursor_x: i32, cursor_y: i32) -> bool {
        let _ = (dx, dy);
        self.last_cursor = (cursor_x, cursor_y);

        for i in self.children_by_layer_desc() {
            let child = &mut self.children[i];
            if child.dragging {
                if child.clamp_to_parent {
                    child.bounds = Some(crate::geometry::Rect::new(0, 0, self.w, self.h));
                }
                if child.handle_motion(dx, dy, cursor_x, cursor_y) {
                    return true;
                }
            }
        }

        if !self.dragging {
            return false;
        }

        let mut new_x = cursor_x - self.drag_offset.0;
        let mut new_y = cursor_y - self.drag_offset.1;

        if self.clamp_to_screen {
            if let Some(x11) = &self.x11 {
                let (sw, sh) = x11.screen_size();
                let (sw, sh) = (sw as i32, sh as i32);
                let max_x = (sw - self.w).max(0);
                let max_y = (sh - self.h).max(0);
                if max_x > 0 {
                    new_x = new_x.clamp(0, max_x);
                }
                if max_y > 0 {
                    new_y = new_y.clamp(0, max_y);
                }
            }
        }

        if self.x == new_x && self.y == new_y {
            return false;
        }

        self.x = new_x;
        self.y = new_y;
        let _ = self.apply_geometry();
        true
    }

    pub fn handle_release(
        &mut self,
        button: u8,
        cursor_x: i32,
        cursor_y: i32,
        theme: Option<&Theme>,
    ) -> bool {
        let _ = theme;
        let was_dragging = self.dragging;

        self.dragging = false;
        if self.pressed {
            self.pressed = false;
            self.dirty = true;
            if let Some(mut cb) = self.callbacks.as_mut().and_then(|c| c.on_release.take()) {
                cb(self, cursor_x, cursor_y, button);
                if let Some(c) = self.callbacks.as_mut() {
                    c.on_release = Some(cb);
                }
            }
        }
        for child in self.children.iter_mut() {
            child.handle_release(button, cursor_x, cursor_y, theme);
        }
        was_dragging
    }
}
