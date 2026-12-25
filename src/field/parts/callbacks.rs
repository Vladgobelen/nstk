//! Колбэки события для `Field`.

use std::rc::Rc;

use crate::buffer::PixelBuffer;
use crate::field::{Field, Theme};
use crate::geometry::Rect;
use crate::x11::keyboard::KeyEvent;

pub struct Callbacks {
    pub on_click: Option<Box<dyn FnMut(&mut Field, i32, i32, u8)>>,
    pub on_release: Option<Box<dyn FnMut(&mut Field, i32, i32, u8)>>,
    pub on_hover: Option<Box<dyn FnMut(&mut Field, i32, i32) -> bool>>,
    pub on_key: Option<Box<dyn FnMut(&mut Field, char, u16) -> bool>>,
    pub on_key_event: Option<Box<dyn FnMut(&mut Field, KeyEvent, u16) -> bool>>,
    pub on_blur: Option<Box<dyn FnMut(&mut Field)>>,
    pub on_draw: Option<Rc<dyn Fn(&mut PixelBuffer, Rect, &Theme, f32)>>,
}

impl Default for Callbacks {
    fn default() -> Self {
        Self {
            on_click: None,
            on_release: None,
            on_hover: None,
            on_key: None,
            on_key_event: None,
            on_blur: None,
            on_draw: None,
        }
    }
}
