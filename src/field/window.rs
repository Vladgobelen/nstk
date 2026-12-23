//! X11-окно поля.

use std::rc::Rc;

use crate::buffer::PixelBuffer;
use crate::geometry::Rect;
use crate::x11::window::WindowType;
use crate::x11::X11Backend;

use super::parts::WindowState;
use super::Field;

pub struct FieldWindow {
    pub inner: crate::x11::window::X11Window,
    pub(crate) x11: Rc<X11Backend>,
    pub(crate) win_type: WindowType,
    pub(crate) decorated: bool,
    pub(crate) alive: bool,
}

impl Drop for FieldWindow {
    fn drop(&mut self) {
        if !self.alive {
            return;
        }
        let conn = self.x11.conn.borrow();
        let _ = crate::x11::window::destroy(&conn, &self.inner);
    }
}

impl FieldWindow {
    pub fn set_type(&mut self, kind: WindowType) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.x11.conn.borrow();
        crate::x11::window::set_window_type(&conn, &self.inner, &self.x11.atoms, kind)?;
        let needs_or = kind.requires_override_redirect();
        self.decorated = !needs_or
            && matches!(
                kind,
                WindowType::Normal | WindowType::Dialog | WindowType::Utility
            );
        crate::x11::window::set_decorated(&conn, &self.inner, self.decorated)?;
        self.win_type = kind;
        Ok(())
    }

    pub fn set_decorated(&mut self, decorated: bool) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.x11.conn.borrow();
        crate::x11::window::set_decorated(&conn, &self.inner, decorated)?;
        self.decorated = decorated;
        Ok(())
    }

    pub fn set_title(&self, title: &str) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.x11.conn.borrow();
        crate::x11::window::set_title(&conn, &self.inner, &self.x11.atoms, title)?;
        Ok(())
    }

    pub fn set_strut(
        &self,
        edge: u32,
        thickness: u32,
        length: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.x11.conn.borrow();
        crate::x11::window::set_strut(&conn, &self.inner, &self.x11.atoms, edge, thickness, length)?;
        Ok(())
    }

    pub fn clear_strut(&self) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.x11.conn.borrow();
        crate::x11::window::clear_strut(&conn, &self.inner, &self.x11.atoms)?;
        Ok(())
    }
}

pub fn attach_window(
    field: &mut Field,
    x11: Rc<X11Backend>,
    x: i32,
    y: i32,
    w: u16,
    h: u16,
    kind: WindowType,
    decorated: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if !field.kind.has_window() {
        return Ok(());
    }

    let override_redirect = kind.requires_override_redirect();

    let conn = x11.conn.borrow();
    let win = crate::x11::window::create(
        &conn,
        x11.root,
        x11.screen_num,
        &x11.atoms,
        x,
        y,
        w,
        h,
        kind,
        decorated,
        override_redirect,
        "",
    )?;
    drop(conn);

    let fw = FieldWindow {
        inner: win,
        x11: Rc::clone(&x11),
        win_type: kind,
        decorated,
        alive: true,
    };
    let buf = PixelBuffer::new(w as u32, h as u32);
    field.window = Some(Box::new(WindowState::new(fw, buf)));
    field.x11 = Some(x11);
    Ok(())
}

impl Field {
    pub fn show(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let (Some(ws), Some(x11)) = (self.window.as_ref(), self.x11.as_ref()) {
            let conn = x11.conn.borrow();
            crate::x11::window::map(&conn, &ws.win.inner)?;
            drop(conn);

            if self.grab_pointer {
                let _ = x11.grab_pointer(ws.win.inner.id);
            }
        }
        Ok(())
    }

    pub fn hide(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let (Some(ws), Some(x11)) = (self.window.as_ref(), self.x11.as_ref()) {
            if self.grab_pointer {
                let _ = x11.ungrab_pointer();
            }
            let conn = x11.conn.borrow();
            crate::x11::window::unmap(&conn, &ws.win.inner)?;
        }
        Ok(())
    }

    pub fn raise(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let (Some(ws), Some(x11)) = (self.window.as_ref(), self.x11.as_ref()) {
            let conn = x11.conn.borrow();
            crate::x11::window::raise(&conn, &ws.win.inner)?;
        }
        Ok(())
    }

    pub fn apply_geometry(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let (Some(ws), Some(x11)) = (self.window.as_ref(), self.x11.as_ref()) {
            let conn = x11.conn.borrow();
            crate::x11::window::move_resize(
                &conn,
                &ws.win.inner,
                self.x,
                self.y,
                self.w as u16,
                self.h as u16,
            )?;
        }

        if self.kind.has_window() {
            let want_w = self.w.max(1) as u32;
            let want_h = self.h.max(1) as u32;
            if let Some(ws) = self.window.as_mut() {
                if ws.buf.width != want_w || ws.buf.height != want_h {
                    ws.buf = PixelBuffer::new(want_w, want_h);
                }
            }
        }

        self.layout(Rect::new(0, 0, self.w, self.h));
        self.dirty = true;
        Ok(())
    }

    pub fn sync_position(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let (Some(ws), Some(x11)) = (self.window.as_ref(), self.x11.as_ref()) {
            if let Ok((x, y)) = x11.get_window_position(ws.win.inner.id) {
                self.x = x;
                self.y = y;
            }
        }
        Ok(())
    }
}
