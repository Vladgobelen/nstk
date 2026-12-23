//! API фона, рамки, изображения, pressed.
//!
//! - `set_bg*` — фон (прямо в `Field`, «горячее», читается в `paint_self`).
//! - `set_border*` — рамка (в `Option<Box<BorderStyle>>`, лениво).
//! - `set_image` / `clear_image` — картинка (в `Option<Box<Image>>`, лениво).
//! - `set_pressed` / `is_pressed` — состояние нажатия (прямо в `Field`).
//!
//! `set_border_radius*` принимает `i32` (для обратной совместимости
//! с примерами и `ButtonStyle`), внутри клампит в `u8` (0..=255)
//! и пишет в `BorderStyle.radius`.

use crate::color::Color;
use crate::field::parts::{BorderStyle, Image};
use crate::field::Field;

impl Field {
    // ---- Фон (горячее, прямо в Field) ----

    pub fn set_bg(&mut self, color: Option<Color>) {
        if self.bg_color != color {
            self.bg_color = color;
            self.dirty = true;
        }
    }

    pub fn set_bg_hover(&mut self, color: Option<Color>) {
        if self.bg_hover != color {
            self.bg_hover = color;
            self.dirty = true;
        }
    }

    pub fn set_bg_pressed(&mut self, color: Option<Color>) {
        if self.bg_pressed != color {
            self.bg_pressed = color;
            self.dirty = true;
        }
    }

    // ---- Рамка (Option<Box<BorderStyle>>) ----

    pub fn set_border(&mut self, color: Option<Color>) {
        let b = self.border_mut();
        if b.color != color {
            b.color = color;
            self.dirty = true;
        }
    }

    pub fn set_border_width(&mut self, width: i32) {
        let w = width.clamp(0, 255) as u8;
        let b = self.border_mut();
        if b.width != w {
            b.width = w;
            self.dirty = true;
        }
    }

    pub fn set_border_hover(&mut self, color: Option<Color>) {
        let b = self.border_mut();
        if b.hover != color {
            b.hover = color;
            self.dirty = true;
        }
    }

    pub fn set_border_pressed(&mut self, color: Option<Color>) {
        let b = self.border_mut();
        if b.pressed != color {
            b.pressed = color;
            self.dirty = true;
        }
    }

    pub fn set_border_radius(&mut self, radius: i32) {
        let r = radius.clamp(0, 255) as u8;
        let radii = (r, r, r, r);
        let b = self.border_mut();
        if b.radius != radii {
            b.radius = radii;
            self.dirty = true;
        }
    }

    pub fn set_border_radius_each(&mut self, tl: i32, tr: i32, br: i32, bl: i32) {
        let radii = (
            tl.clamp(0, 255) as u8,
            tr.clamp(0, 255) as u8,
            br.clamp(0, 255) as u8,
            bl.clamp(0, 255) as u8,
        );
        let b = self.border_mut();
        if b.radius != radii {
            b.radius = radii;
            self.dirty = true;
        }
    }

    /// Прочитать рамку (если есть).
    pub fn border(&self) -> Option<&BorderStyle> {
        self.border.as_deref()
    }

    // ---- Состояние нажатия (горячее, прямо в Field) ----

    pub fn set_pressed(&mut self, pressed: bool) {
        if self.pressed != pressed {
            self.pressed = pressed;
            self.dirty = true;
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    // ---- Изображение (Option<Box<Image>>) ----

    pub fn set_image(&mut self, w: i32, h: i32, pixels: Vec<u32>) {
        match Image::new(w, h, pixels) {
            Some(img) => {
                let changed = match self.image.as_ref() {
                    Some(old) => {
                        old.w != img.w
                            || old.h != img.h
                            || old.pixels.len() != img.pixels.len()
                            || old.pixels.as_ptr() != img.pixels.as_ptr()
                    }
                    None => true,
                };
                if changed {
                    self.image = Some(Box::new(img));
                    self.dirty = true;
                }
            }
            None => {
                // Невалидный размер — сбрасываем картинку.
                if self.image.is_some() {
                    self.image = None;
                    self.dirty = true;
                }
            }
        }
    }

    pub fn clear_image(&mut self) {
        if self.image.is_some() {
            self.image = None;
            self.dirty = true;
        }
    }

    /// Прочитать изображение (если есть).
    pub fn image(&self) -> Option<&Image> {
        self.image.as_deref()
    }
}