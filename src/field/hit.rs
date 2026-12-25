//! Поиск поля под точкой (hit-test) с учётом слоёв.

use super::{Field, FieldKind};

impl Field {
    pub fn hit_test(&self, x: i32, y: i32) -> Option<&Field> {
        if !self.visible {
            return None;
        }

        let is_window = matches!(self.kind, FieldKind::Root | FieldKind::Popup);
        if !is_window && !self.rect().contains(x, y) {
            return None;
        }

        for i in self.children_by_layer_desc() {
            let child = &self.children[i];
            let lx = x - child.x;
            let ly = y - child.y;
            if let Some(hit) = child.hit_test(lx, ly) {
                return Some(hit);
            }
        }

        Some(self)
    }

    pub fn hit_test_mut(&mut self, x: i32, y: i32) -> Option<&mut Field> {
        if !self.visible {
            return None;
        }

        let is_window = matches!(self.kind, FieldKind::Root | FieldKind::Popup);
        if !is_window && !self.rect().contains(x, y) {
            return None;
        }

        let order = self.children_by_layer_desc();

        let mut hit_index: Option<usize> = None;
        for &i in &order {
            let child = &self.children[i];
            if !child.visible {
                continue;
            }
            let child_is_window = matches!(child.kind, FieldKind::Root | FieldKind::Popup);
            let lx = x - child.x;
            let ly = y - child.y;
            if child_is_window || child.rect().contains(lx, ly) {
                hit_index = Some(i);
                break;
            }
        }

        if let Some(i) = hit_index {
            let child = &mut self.children[i];
            let lx = x - child.x;
            let ly = y - child.y;
            return child.hit_test_mut(lx, ly);
        }

        Some(self)
    }
}
