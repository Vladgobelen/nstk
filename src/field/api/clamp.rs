//! API ограничений (screen / parent / bounds).
//!
//! `screen_size` берётся из `X11Backend` (глобальный). `Field` наследует
//! `x11: Option<Rc<X11Backend>>` (для `Root`/`Popup` — задан, для `Child` —
//! тоже, если `nspanel` проставил).
//!
//! `clamp_position`:
//! - если `clamp_to_screen = false` — skip.
//! - если `x11 = None` — skip (не знаем экран).
//! - иначе — `screen_size()` из `X11Backend`, клампит в `[0, sw-w] × [0, sh-h]`.

use crate::field::Field;
use crate::geometry::Rect;

impl Field {
    pub fn set_clamp_to_screen(&mut self, v: bool) {
        eprintln!(
            "[clamp] set_clamp_to_screen: v={} old={}",
            v, self.clamp_to_screen
        );
        if self.clamp_to_screen != v {
            self.clamp_to_screen = v;
        }
    }

    pub fn set_clamp_to_parent(&mut self, v: bool) {
        if self.clamp_to_parent != v {
            self.clamp_to_parent = v;
        }
    }

    pub fn clamp_position(&mut self) -> bool {
        eprintln!(
            "[clamp] clamp_position: ENTER clamp_to_screen={} x11={} rect=({},{},{},{})",
            self.clamp_to_screen,
            self.x11.is_some(),
            self.x, self.y, self.w, self.h
        );

        if !self.clamp_to_screen {
            eprintln!("[clamp] clamp_position: clamp_to_screen=false -> skip");
            return false;
        }

        let Some(x11) = self.x11.as_ref() else {
            eprintln!("[clamp] clamp_position: x11=None -> skip (нет X11Backend)");
            return false;
        };

        let (sw, sh) = x11.screen_size();
        let sw = sw as i32;
        let sh = sh as i32;

        let max_x = (sw - self.w).max(0);
        let max_y = (sh - self.h).max(0);
        let nx = self.x.clamp(0, max_x);
        let ny = self.y.clamp(0, max_y);
        let clamped = nx != self.x || ny != self.y;

        eprintln!(
            "[clamp] clamp_position: want=({},{}) got=({},{}) rect=({}x{}) screen=({}x{}) max=({},{}) clamped={}",
            self.x, self.y, nx, ny,
            self.w, self.h, sw, sh, max_x, max_y, clamped
        );

        if clamped {
            self.x = nx;
            self.y = ny;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn set_bounds(&mut self, bounds: Option<Rect>) {
        if self.bounds != bounds {
            self.bounds = bounds;
            self.clamp_self();
            let local_rect = Rect::new(0, 0, self.w, self.h);
            for child in &mut self.children {
                child.layout(local_rect);
            }
            self.dirty = true;
        }
    }

    fn clamp_self(&mut self) {
        if let Some(b) = self.bounds {
            let max_x = (b.x + b.w - self.w).max(b.x);
            let max_y = (b.y + b.h - self.h).max(b.y);
            let nx = self.x.clamp(b.x, max_x);
            let ny = self.y.clamp(b.y, max_y);
            if nx != self.x || ny != self.y {
                self.x = nx;
                self.y = ny;
                self.dirty = true;
            }
        }
    }
}
