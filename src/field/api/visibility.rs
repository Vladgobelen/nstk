//! API видимости, alpha.
//!
//! После декомпозиции `Field`:
//! - `visible`, `alpha`, `alpha_isolate` — остаются прямо в `Field`
//!   (горячие, читаются в `compose`/`draw_into` на каждый кадр).
//! - `overflow` — **убран**. Раньше был флагом «на будущее», в рендере
//!   не читался. Если понадобится — вернуть поле в `Field` и метод сюда.
//!
//! `set_visible` / `set_alpha` / `set_alpha_isolate` — без изменений
//! по сигнатурам и поведению (меняют поле только если значение
//! реально изменилось, ставят `dirty = true`).

use crate::field::Field;

impl Field {
    pub fn set_visible(&mut self, visible: bool) {
        if self.visible != visible {
            self.visible = visible;
            self.dirty = true;
        }
    }

    pub fn set_alpha(&mut self, alpha: f32) {
        let alpha = alpha.clamp(0.0, 1.0);
        if (self.alpha - alpha).abs() > f32::EPSILON {
            self.alpha = alpha;
            self.dirty = true;
        }
    }

    pub fn set_alpha_isolate(&mut self, isolate: bool) {
        if self.alpha_isolate != isolate {
            self.alpha_isolate = isolate;
            self.dirty = true;
        }
    }
}