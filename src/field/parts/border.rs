//! Рамка поля: цвет, толщина, hover/pressed, радиусы скругления.

use crate::color::Color;

/// Рамка поля.
#[derive(Clone, Copy, Debug)]
pub struct BorderStyle {
    pub color: Option<Color>,
    pub width: u8,
    pub hover: Option<Color>,
    pub pressed: Option<Color>,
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
    pub fn radius_i32(&self) -> (i32, i32, i32, i32) {
        (
            self.radius.0 as i32,
            self.radius.1 as i32,
            self.radius.2 as i32,
            self.radius.3 as i32,
        )
    }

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
