//! Колбэки поля: клик, hover, клавиши, своя отрисовка.
//!
//! Одна ответственность: хранить `Option<...>` для четырёх колбэков
//! и давать к ним доступ. Никакой логики вызова — это `event.rs` /
//! `render/*`. Здесь только структура.
//!
//! Вынесено из `Field` в `Option<Box<Callbacks>>`, потому что у
//! большинства `Child` колбэков нет (`None` = 8 байт вместо ~56).

use std::rc::Rc;

use crate::buffer::PixelBuffer;
use crate::field::{ClickFn, DrawFn, HoverFn, KeyFn, Theme};
use crate::geometry::Rect;

/// Колбэки поля. Все поля — `Option`, потому что у большинства
/// полей их нет.
pub struct Callbacks {
    pub on_click: Option<ClickFn>,
    pub on_hover: Option<HoverFn>,
    pub on_key: Option<KeyFn>,
    pub on_draw: Option<Rc<DrawFn>>,
}

impl Default for Callbacks {
    fn default() -> Self {
        Self {
            on_click: None,
            on_hover: None,
            on_key: None,
            on_draw: None,
        }
    }
}

impl Callbacks {
    pub fn new() -> Self {
        Self::default()
    }

    /// Есть ли хоть один колбэк.
    pub fn is_empty(&self) -> bool {
        self.on_click.is_none()
            && self.on_hover.is_none()
            && self.on_key.is_none()
            && self.on_draw.is_none()
    }

    /// Установить `on_click`.
    pub fn set_on_click<F>(&mut self, f: F)
    where
        F: FnMut(&mut crate::field::Field, i32, i32, u8) + 'static,
    {
        self.on_click = Some(Box::new(f));
    }

    /// Установить `on_hover`.
    pub fn set_on_hover<F>(&mut self, f: F)
    where
        F: FnMut(&mut crate::field::Field, i32, i32) -> bool + 'static,
    {
        self.on_hover = Some(Box::new(f));
    }

    /// Установить `on_key`.
    pub fn set_on_key<F>(&mut self, f: F)
    where
        F: FnMut(&mut crate::field::Field, char, u16) -> bool + 'static,
    {
        self.on_key = Some(Box::new(f));
    }

    /// Установить `on_draw`.
    pub fn set_on_draw<F>(&mut self, f: F)
    where
        F: Fn(&mut PixelBuffer, Rect, &Theme, f32) + 'static,
    {
        self.on_draw = Some(Rc::new(f));
    }
}