//! Текст поля: содержимое, выравнивание, размер, цвет, автоподбор.
//!
//! Вынесено из `Field` в `Option<Box<Text>>`, потому что текст есть
//! далеко не у всех полей (у контейнеров, фонов, оверлеев — `None`).
//! Экономия: 7 полей (≈48 байт) → 8 байт указателя у `Child` без текста.

use crate::color::Color;
use crate::field::TextAnchor;

/// Текст поля.
#[derive(Clone, Debug)]
pub struct Text {
    /// Содержимое. Пустая строка — валидное значение (текст есть, но пустой).
    pub content: String,
    /// Как выравнивать текст внутри поля.
    pub anchor: TextAnchor,
    /// Размер шрифта. `0.0` — подобрать автоматически (через `fit` / `one_line`).
    pub size: f32,
    /// Цвет текста.
    pub color: Color,
    /// Подбирать ли размер под многострочный текст.
    pub fit: bool,
    /// Отступ при подборе размера.
    pub fit_padding: i32,
    /// Подбирать ли размер под одну строку (без переноса).
    pub one_line: bool,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            content: String::new(),
            anchor: TextAnchor::default(),
            size: 0.0,
            color: Color::WHITE,
            fit: false,
            fit_padding: 2,
            one_line: false,
        }
    }
}

impl Text {
    /// Создать текст с содержимым и дефолтными остальными полями.
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ..Default::default()
        }
    }

    /// Есть ли что рисовать (непустая строка).
    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    /// Срез содержимого.
    pub fn as_str(&self) -> &str {
        &self.content
    }
}