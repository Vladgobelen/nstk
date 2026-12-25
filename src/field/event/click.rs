//! Обработка кликов мыши по дереву `Field`.

use super::super::Field;
use super::local_hit;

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
            if self.closes_popup {
                return (true, true);
            }
        }
        (false, false)
    }
}
