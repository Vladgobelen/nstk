//! Виджет «Кнопка» на основе `Field`.

use crate::color::Color;
use crate::field::{Field, TextAnchor};

#[derive(Clone, Copy)]
pub struct ButtonStyle {
    pub bg: Color,
    pub bg_hover: Color,
    pub bg_pressed: Color,
    pub text: Color,
    pub border: Option<Color>,
    pub border_hover: Option<Color>,
    pub border_pressed: Option<Color>,
    pub border_width: i32,
    pub border_radius: (i32, i32, i32, i32),
}

impl Default for ButtonStyle {
    fn default() -> Self {
        Self {
            bg: Color::rgb(0x40, 0x40, 0x40),
            bg_hover: Color::rgb(0x55, 0x55, 0x55),
            bg_pressed: Color::rgb(0x30, 0x30, 0x30),
            text: Color::WHITE,
            border: Some(Color::rgb(0x80, 0x80, 0x80)),
            border_hover: Some(Color::rgb(0xC0, 0xC0, 0xC0)),
            border_pressed: Some(Color::rgb(0xFF, 0xFF, 0xFF)),
            border_width: 1,
            border_radius: (4, 4, 4, 4),
        }
    }
}

pub struct Button {
    pub field: Field,
}

impl Button {
    pub fn new(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        label: impl Into<String>,
        style: ButtonStyle,
    ) -> Self {
        let mut field = Field::new(x, y, w, h);

        field.set_bg(Some(style.bg));
        field.set_bg_hover(Some(style.bg_hover));
        field.set_bg_pressed(Some(style.bg_pressed));

        field.set_text(label);
        field.set_text_anchor(TextAnchor::Center { padding: 4 });
        field.set_text_size(12.0);
        field.set_text_color(style.text);

        field.set_border(style.border);
        field.set_border_width(style.border_width);
        field.set_border_hover(style.border_hover);
        field.set_border_pressed(style.border_pressed);
        let (tl, tr, br, bl) = style.border_radius;
        field.set_border_radius_each(tl, tr, br, bl);

        Self { field }
    }

    /// Установить свой колбэк клика.
    pub fn set_on_click<F>(&mut self, mut f: F) -> &mut Self
    where
        F: FnMut(&mut Field, i32, i32, u8) + 'static,
    {
        self.field.set_on_click(move |field, x, y, b| {
            f(field, x, y, b);
        });
        self
    }

    /// Установить свой колбэк отжатия.
    pub fn set_on_release<F>(&mut self, f: F) -> &mut Self
    where
        F: FnMut(&mut Field, i32, i32, u8) + 'static,
    {
        self.field.set_on_release(f);
        self
    }

    /// Установить свой колбэк клавиш.
    pub fn set_on_key<F>(&mut self, f: F) -> &mut Self
    where
        F: FnMut(&mut Field, char, u16) -> bool + 'static,
    {
        self.field.set_on_key(f);
        self
    }

    /// Забрать `Field` для добавления в дерево.
    pub fn into_field(self) -> Field {
        self.field
    }
}
