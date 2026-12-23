//! API слоя (z-порядок).
//!
//! - `set_layer(layer)` — установить слой. Меняет только если
//!   значение изменилось (`dirty = true`).
//! - `layer() -> u8` — текущий слой.
//!
//! Слой: `u8` (0..=255). Чем больше — тем выше. Дефолт `0`.
//! Соглашение (не enforced): `0` панель, `1` overlay, `2` виджеты,
//! `3` попап. Отрицательных слоёв нет — `u8` беззнаковый.
//!
//! `hit_test` идёт от большего к меньшему, `compose`/`draw_into` —
//! от меньшего к большему.

use crate::field::Field;

impl Field {
    pub fn set_layer(&mut self, layer: u8) {
        if self.layer != layer {
            self.layer = layer;
            self.dirty = true;
        }
    }

    pub fn layer(&self) -> u8 {
        self.layer
    }
}