//! События поля: клик, hover, клавиши, drag.

use crate::x11::keyboard::KeyEvent;

use super::Field;

fn local_hit(f: &Field, x: i32, y: i32) -> bool {
    x >= 0 && x < f.w && y >= 0 && y < f.h
}

impl Field {
    pub fn handle_click(&mut self, x: i32, y: i32, button: u8) -> bool {
        self.handle_click_with_close(x, y, button).0
    }

    pub fn handle_click_with_close(&mut self, x: i32, y: i32, button: u8) -> (bool, bool) {
        if self.grab_pointer && !local_hit(self, x, y) {
            self.visible = false;
            let _ = self.hide();
            self.grab_pointer = false;
            return (true, true);
        }
        if !self.visible {
            return (false, false);
        }
        for i in self.children_by_layer_desc() {
            let child = &mut self.children[i];
            let lx = x - child.x;
            let ly = y - child.y;
            if local_hit(child, lx, ly) {
                let (hit, close) = child.handle_click_with_close(lx, ly, button);
                if hit {
                    return (true, close);
                }
            }
        }
        if local_hit(self, x, y) {
            if let Some(cb) = self.callbacks.as_mut().and_then(|c| c.on_click.take()) {
                let mut cb = cb;
                cb(self, x, y, button);
                let cbs = self.callbacks_mut();
                if cbs.on_click.is_none() {
                    cbs.on_click = Some(cb);
                }
                return (true, self.closes_popup);
            }
        }
        (false, false)
    }

    pub fn handle_hover(&mut self, x: i32, y: i32) -> bool {
        if !self.visible {
            return false;
        }
        let mut changed = false;
        for i in self.children_by_layer_desc() {
            let child = &mut self.children[i];
            let lx = x - child.x;
            let ly = y - child.y;
            if child.handle_hover(lx, ly) {
                changed = true;
            }
        }
        let inside = local_hit(self, x, y);
        if self.hovered != inside {
            self.hovered = inside;
            self.dirty = true;
            changed = true;
        }
        if changed || inside {
            if let Some(cb) = self.callbacks.as_mut().and_then(|c| c.on_hover.take()) {
                let mut cb = cb;
                if cb(self, x, y) {
                    changed = true;
                }
                let cbs = self.callbacks_mut();
                if cbs.on_hover.is_none() {
                    cbs.on_hover = Some(cb);
                }
            }
        }
        changed
    }

    pub fn handle_key_event(&mut self, key: KeyEvent, mods: u16) -> bool {
        if !self.visible {
            return false;
        }
        for i in self.children_by_layer_desc() {
            let child = &mut self.children[i];
            if child.focused && child.handle_key_event(key, mods) {
                return true;
            }
        }
        if self.focused {
            if let Some(cb) = self.callbacks.as_mut().and_then(|c| c.on_key_event.take()) {
                let mut cb = cb;
                let handled = cb(self, key, mods);
                let cbs = self.callbacks_mut();
                if cbs.on_key_event.is_none() {
                    cbs.on_key_event = Some(cb);
                }
                if handled {
                    return true;
                }
            }
            let ch = match key {
                KeyEvent::Char(c) => c,
                KeyEvent::Enter => '\r',
                KeyEvent::Backspace => '\x08',
                KeyEvent::Escape => '\x1b',
                KeyEvent::Tab => '\t',
                _ => '\0',
            };
            if ch != '\0' {
                return self.handle_key(ch, mods);
            }
        }
        false
    }

    pub fn handle_key(&mut self, ch: char, mods: u16) -> bool {
        if !self.visible {
            return false;
        }
        for i in self.children_by_layer_desc() {
            let child = &mut self.children[i];
            if child.focused && child.handle_key(ch, mods) {
                return true;
            }
        }
        if self.focused {
            if let Some(cb) = self.callbacks.as_mut().and_then(|c| c.on_key.take()) {
                let mut cb = cb;
                let handled = cb(self, ch, mods);
                let cbs = self.callbacks_mut();
                if cbs.on_key.is_none() {
                    cbs.on_key = Some(cb);
                }
                if handled {
                    return true;
                }
            }
            let has_on_click = self
                .callbacks
                .as_ref()
                .map(|c| c.on_click.is_some())
                .unwrap_or(false);
            if (ch == ' ' || ch == '\n') && has_on_click {
                let cx = self.w / 2;
                let cy = self.h / 2;
                if let Some(cb) = self.callbacks.as_mut().and_then(|c| c.on_click.take()) {
                    let mut cb = cb;
                    cb(self, cx, cy, 1);
                    let cbs = self.callbacks_mut();
                    if cbs.on_click.is_none() {
                        cbs.on_click = Some(cb);
                    }
                    return true;
                }
            }
        }
        false
    }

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
        theme: Option<&super::Theme>,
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
