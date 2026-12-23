//! API dirty / invalidate.
//!
//! - `invalidate(Invalidate)` — пометить грязным (`SelfOnly`/`Recursive`).
//! - `is_dirty() -> bool` — рекурсивно.
//! - `clear_dirty()` — рекурсивно.
//! - `mark_dirty()`, `mark_clean()` — только self.

use crate::field::{Field, Invalidate};

impl Field {
    pub fn invalidate(&mut self, mode: Invalidate) {
        self.dirty = true;
        if mode == Invalidate::Recursive {
            for child in &mut self.children {
                child.invalidate(Invalidate::Recursive);
            }
        }
    }

    pub fn is_dirty(&self) -> bool {
        if self.dirty {
            return true;
        }
        self.children.iter().any(|c| c.is_dirty())
    }

    pub fn clear_dirty(&mut self) {
        self.dirty = false;
        for child in &mut self.children {
            child.clear_dirty();
        }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }
}