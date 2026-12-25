//! API колбэков.

use crate::buffer::PixelBuffer;
use crate::field::{Field, Theme};
use crate::geometry::Rect;
use crate::x11::keyboard::KeyEvent;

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

    pub fn set_on_key_event<F>(&mut self, f: F)
    where
        F: FnMut(&mut Field, KeyEvent, u16) -> bool + 'static,
    {
        self.callbacks_mut().on_key_event = Some(Box::new(f));
    }

    pub fn set_on_blur<F>(&mut self, f: F)
    where
        F: FnMut(&mut Field) + 'static,
    {
        self.callbacks_mut().on_blur = Some(Box::new(f));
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
