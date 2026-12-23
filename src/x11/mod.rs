//! Низкоуровневый X11: соединение, атомы, окна, put_image, grab.

pub mod atom;
pub mod connection;
pub mod window;

use std::cell::RefCell;
use std::os::fd::AsRawFd;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;

use atom::Atoms;

pub struct X11Backend {
    pub(crate) conn: RefCell<RustConnection>,
    pub(crate) screen_num: usize,
    pub root: Window,
    pub atoms: Atoms,
}

impl X11Backend {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (conn, screen_num) = connection::connect()?;
        let root = conn.setup().roots[screen_num].root;
        let atoms = Atoms::intern(&conn)?;
        Ok(Self {
            conn: RefCell::new(conn),
            screen_num,
            root,
            atoms,
        })
    }

    pub fn as_raw_fd(&self) -> std::os::fd::RawFd {
        self.conn.borrow().stream().as_raw_fd()
    }

    pub fn screen_size(&self) -> (u16, u16) {
        let conn = self.conn.borrow();
        let screen = &conn.setup().roots[self.screen_num];
        (screen.width_in_pixels, screen.height_in_pixels)
    }

    pub fn poll_event(&self) -> Result<Option<x11rb::protocol::Event>, Box<dyn std::error::Error>> {
        Ok(self.conn.borrow_mut().poll_for_event()?)
    }

    pub fn grab_pointer(&self, win: Window) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.conn.borrow();
        eprintln!("[x11] grab_pointer win=0x{:x} owner_events=false", win);
        let r = conn.grab_pointer(
            false,
            win,
            EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION,
            GrabMode::ASYNC,
            GrabMode::ASYNC,
            x11rb::NONE,
            x11rb::NONE,
            x11rb::CURRENT_TIME,
        );
        match r {
            Ok(_) => eprintln!("[x11] grab_pointer request sent"),
            Err(e) => eprintln!("[x11] grab_pointer FAILED: {e}"),
        }
        conn.flush()?;
        Ok(())
    }

    pub fn ungrab_pointer(&self) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.conn.borrow();
        eprintln!("[x11] ungrab_pointer");
        let r = conn.ungrab_pointer(x11rb::CURRENT_TIME);
        match r {
            Ok(_) => eprintln!("[x11] ungrab_pointer request sent"),
            Err(e) => eprintln!("[x11] ungrab_pointer FAILED: {e}"),
        }
        conn.flush()?;
        Ok(())
    }

    pub fn get_window_position(&self, win: u32) -> Result<(i32, i32), Box<dyn std::error::Error>> {
        use x11rb::protocol::xproto::ConnectionExt;
        let conn = self.conn.borrow();
        let geo = conn.get_geometry(win)?.reply()?;
        Ok((geo.x as i32, geo.y as i32))
    }
}