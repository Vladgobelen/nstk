//! Обработка наведения указателя (`hover`) по дереву `Field`.

use super::super::Field;
use super::local_hit;

impl Field {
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
}
