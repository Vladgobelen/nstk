//! Обработка клавиатурного ввода (`KeyEvent` и `char`) и сброс фокуса по дереву `Field`.

use crate::x11::keyboard::KeyEvent;

use super::super::Field;

impl Field {
    pub fn clear_focus_recursive(&mut self) {
        if self.focused {
            self.focused = false;
            self.dirty = true;
            if let Some(mut cb) = self.callbacks.as_mut().and_then(|c| c.on_blur.take()) {
                cb(self);
                if let Some(c) = self.callbacks.as_mut() {
                    c.on_blur = Some(cb);
                }
            }
        }
        for child in &mut self.children {
            child.clear_focus_recursive();
        }
    }

    pub fn handle_key_event(&mut self, key: KeyEvent, mods: u16) -> bool {
        if !self.visible {
            return false;
        }
        for i in self.children_by_layer_desc() {
            let child = &mut self.children[i];
            if child.handle_key_event(key, mods) {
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
            if child.handle_key(ch, mods) {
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
}
