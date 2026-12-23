//! API колбэков.
//!
//! Все сеттеры работают через `self.callbacks.get_or_insert_with(...)` —
//! колбэки создаются лениво, при первом `set_on_*`. Если ни одного
//! колбэка нет, `self.callbacks == None`, и `Field` весит на ~48 байт
//! меньше.
//!
//! - `set_on_click(FnMut(&mut Field, i32, i32, u8))`.
//! - `set_on_hover(FnMut(&mut Field, i32, i32) -> bool)`.
//! - `set_on_key(FnMut(&mut Field, char, u16) -> bool)`.
//! - `set_on_draw(Fn(&mut PixelBuffer, Rect, &Theme, f32))`.

use crate::buffer::PixelBuffer;
use crate::field::{Field, Theme};
use crate::geometry::Rect;

impl Field {
    pub fn set_on_click<F>(&mut self, f: F)
    where
        F: FnMut(&mut Field, i32, i32, u8) + 'static,
    {
        self.callbacks_mut().on_click = Some(Box::new(f));
    }

    pub fn set_on_key<F>(&mut self, f: F)
    where
        F: FnMut(&mut Field, char, u16) -> bool + 'static,
    {
        self.callbacks_mut().on_key = Some(Box::new(f));
    }

    pub fn set_on_draw<F>(&mut self, f: F)
    where
        F: Fn(&mut PixelBuffer, Rect, &Theme, f32) + 'static,
    {
        self.callbacks_mut().on_draw = Some(std::rc::Rc::new(f));
        self.dirty = true;
    }

    pub fn set_on_hover<F>(&mut self, f: F)
    where
        F: FnMut(&mut Field, i32, i32) -> bool + 'static,
    {
        self.callbacks_mut().on_hover = Some(Box::new(f));
    }

    pub fn set_on_release<F>(&mut self, f: F)
    where
        F: FnMut(&mut Field, i32, i32, u8) + 'static,
    {
        self.callbacks_mut().on_release = Some(Box::new(f));
    }
}