//! API текста.
//!
//! Все сеттеры работают через `self.text.get_or_insert_with(...)` —
//! текст создаётся лениво, при первом `set_text*`. Если текста нет,
//! `self.text == None`, и `Field` весит на ~40 байт меньше.
//!
//! - `set_text(impl Into<String>)`, `clear_text()`.
//! - `set_text_anchor(TextAnchor)`, `set_text_size(f32)`,
//!   `set_text_color(Color)`, `set_text_fit(padding)`,
//!   `set_text_one_line(bool)`.
//! - `text() -> Option<&str>` — прочитать содержимое.

use crate::color::Color;
use crate::field::{Field, TextAnchor};

impl Field {
    pub fn set_text(&mut self, text: impl Into<String>) {
        let new = text.into();
        let t = self.text_mut();
        if t.content != new {
            t.content = new;
            self.dirty = true;
        }
    }

    pub fn clear_text(&mut self) {
        if self.text.is_some() {
            self.text = None;
            self.dirty = true;
        }
    }

    /// Прочитать текст (если есть).
    pub fn text(&self) -> Option<&str> {
        self.text.as_ref().map(|t| t.as_str())
    }

    pub fn set_text_anchor(&mut self, anchor: TextAnchor) {
        let t = self.text_mut();
        if t.anchor != anchor {
            t.anchor = anchor;
            self.dirty = true;
        }
    }

    pub fn set_text_size(&mut self, size: f32) {
        let t = self.text_mut();
        if (t.size - size).abs() > f32::EPSILON {
            t.size = size;
            self.dirty = true;
        }
    }

    pub fn set_text_color(&mut self, color: Color) {
        let t = self.text_mut();
        if t.color != color {
            t.color = color;
            self.dirty = true;
        }
    }

    pub fn set_text_fit(&mut self, padding: i32) {
        let padding = padding.max(0);
        let t = self.text_mut();
        if !t.fit || t.fit_padding != padding {
            t.fit = true;
            t.fit_padding = padding;
            self.dirty = true;
        }
    }

    pub fn set_text_one_line(&mut self, on: bool) {
        let t = self.text_mut();
        if t.one_line != on {
            t.one_line = on;
            self.dirty = true;
        }
    }
}