//! Рамка поля: цвет, толщина, hover/pressed, радиусы скругления.
//!
//! Вынесено из `Field` в `Option<Box<BorderStyle>>`, потому что рамка
//! есть далеко не у всех полей. Экономия: 6 полей (≈44 байта) → 8 байт
//! указателя у `Child` без рамки.
//!
//! `radius` — `(u8, u8, u8, u8)` вместо `(i32, i32, i32, i32)`:
//! радиусы реально ≤ 255, экономия 12 байт. API `set_border_radius_each`
//! принимает `i32` и клампит в `u8` — снаружи ничего не меняется.

use crate::color::Color;

/// Рамка поля.
#[derive(Clone, Copy, Debug)]
pub struct BorderStyle {
    /// Цвет рамки. `None` — рамки нет.
    pub color: Option<Color>,
    /// Толщина в пикселях (0..=255).
    pub width: u8,
    /// Цвет рамки при наведении.
    pub hover: Option<Color>,
    /// Цвет рамки при нажатии.
    pub pressed: Option<Color>,
    /// Радиусы скругления `(TL, TR, BR, BL)`, 0..=255.
    pub radius: (u8, u8, u8, u8),
}

impl Default for BorderStyle {
    fn default() -> Self {
        Self {
            color: None,
            width: 1,
            hover: None,
            pressed: None,
            radius: (0, 0, 0, 0),
        }
    }
}

impl BorderStyle {
    /// Радиусы как `(i32, i32, i32, i32)` — для `PixelBuffer::fill_rounded_rect`
    /// и `draw_rounded_border`, которые принимают `i32`.
    pub fn radius_i32(&self) -> (i32, i32, i32, i32) {
        (
            self.radius.0 as i32,
            self.radius.1 as i32,
            self.radius.2 as i32,
            self.radius.3 as i32,
        )
    }

    /// Есть ли рамка (цвет задан и толщина > 0).
    pub fn is_visible(&self) -> bool {
        self.color.is_some() && self.width > 0
    }

    /// Цвет рамки с учётом pressed/hover.
    pub fn resolve_color(&self, pressed: bool, hovered: bool) -> Option<Color> {
        let base = self.color?;
        if pressed {
            Some(self.pressed.unwrap_or(base))
        } else if hovered {
            Some(self.hover.unwrap_or(base))
        } else {
            Some(base)
        }
    }
}