//! Состояние X11-окна поля: окно и буфер.

use crate::buffer::PixelBuffer;
use crate::field::window::FieldWindow;

pub struct WindowState {
    pub win: FieldWindow,
    pub buf: PixelBuffer,
}

impl WindowState {
    pub fn new(win: FieldWindow, buf: PixelBuffer) -> Self {
        Self { win, buf }
    }

    pub fn window_id(&self) -> u32 {
        self.win.inner.id
    }

    pub fn buf_size(&self) -> (u32, u32) {
        (self.buf.width, self.buf.height)
    }

    pub fn resize_buf(&mut self, w: i32, h: i32) -> bool {
        let want_w = w.max(1) as u32;
        let want_h = h.max(1) as u32;
        if self.buf.width == want_w && self.buf.height == want_h {
            return false;
        }
        let len = (want_w * want_h) as usize;
        self.buf.width = want_w;
        self.buf.height = want_h;
        self.buf.data.resize(len, 0);
        true
    }
}
