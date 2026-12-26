//! Низкоуровневый X11: соединение, атомы, свойства, EWMH, окна, курсоры, grab, хоткеи, RandR gamma.

pub mod atom;
pub mod connection;
pub mod cursors;
pub mod ewmh;
pub mod hotkeys;
pub mod keyboard;
pub mod keysym;
pub mod props;
pub mod window;

use std::cell::RefCell;
use std::os::fd::AsRawFd;

use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::screensaver::ConnectionExt as _;
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub use atom::Atoms;
pub use cursors::Cursors;
pub use hotkeys::Hotkeys;

pub struct X11Backend {
    pub conn: RefCell<RustConnection>,
    pub(crate) screen_num: usize,
    pub root: Window,
    pub atoms: Atoms,
    pub cursors: Cursors,
}

fn kelvin_to_rgb_scales(kelvin: u32) -> (f64, f64, f64) {
    let temp = (kelvin.clamp(2500, 6500) as f64) / 100.0;

    let r = if temp <= 66.0 {
        255.0
    } else {
        329.698727446 * (temp - 60.0).powf(-0.1332047592)
    };

    let g = if temp <= 66.0 {
        99.4708025861 * temp.ln() - 161.1195681661
    } else {
        288.1221695283 * (temp - 60.0).powf(-0.0755148492)
    };

    let b = if temp >= 66.0 {
        255.0
    } else if temp <= 19.0 {
        0.0
    } else {
        138.5177312231 * (temp - 10.0).ln() - 305.0447927307
    };

    (
        (r / 255.0).clamp(0.20, 1.0),
        (g / 255.0).clamp(0.20, 1.0),
        (b / 255.0).clamp(0.15, 1.0),
    )
}

impl X11Backend {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (conn, screen_num) = connection::connect()?;
        Self::from_connection(conn, screen_num)
    }

    pub fn from_connection(
        conn: RustConnection,
        screen_num: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let root = conn.setup().roots[screen_num].root;
        let atoms = Atoms::intern(&conn)?;
        let cursors = Cursors::load(&conn)?;
        Ok(Self {
            conn: RefCell::new(conn),
            screen_num,
            root,
            atoms,
            cursors,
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

    pub fn idle_ms(&self) -> Option<u64> {
        let conn = self.conn.borrow();
        let cookie = match conn.screensaver_query_info(self.root) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[nstk][x11] screensaver_query_info send error: {e:?}");
                return None;
            }
        };
        match cookie.reply() {
            Ok(info) => Some(info.ms_since_user_input as u64),
            Err(e) => {
                eprintln!("[nstk][x11] screensaver_query_info reply error: {e:?}");
                None
            }
        }
    }

    pub fn poll_event(&self) -> Result<Option<x11rb::protocol::Event>, Box<dyn std::error::Error>> {
        Ok(self.conn.borrow_mut().poll_for_event()?)
    }

    pub fn set_window_cursor(&self, win: Window, cursor_name: &str) {
        let conn = self.conn.borrow();
        let c = self.cursors.by_name(cursor_name);
        self.cursors.apply(&conn, win, c);
        let _ = conn.flush();
    }

    pub fn grab_pointer(&self, win: Window) -> Result<(), Box<dyn std::error::Error>> {
        self.grab_pointer_with_cursor(win, "")
    }

    pub fn grab_pointer_with_cursor(
        &self,
        win: Window,
        cursor_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.conn.borrow();
        let _ = conn.sync();
        let cursor = if cursor_name.is_empty() {
            x11rb::NONE
        } else {
            self.cursors.by_name(cursor_name)
        };
        let mask = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION;
        let reply = conn
            .grab_pointer(
                true,
                win,
                mask,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                x11rb::NONE,
                cursor,
                x11rb::CURRENT_TIME,
            )?
            .reply()?;

        if reply.status != GrabStatus::SUCCESS && reply.status != GrabStatus::ALREADY_GRABBED {
            let _ = conn.ungrab_pointer(x11rb::CURRENT_TIME);
            let _ = conn.sync();
            let _ = conn.grab_pointer(
                true,
                win,
                mask,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                x11rb::NONE,
                cursor,
                x11rb::CURRENT_TIME,
            );
        }
        conn.flush()?;
        Ok(())
    }

    pub fn ungrab_pointer(&self) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.conn.borrow();
        let _ = conn.ungrab_pointer(x11rb::CURRENT_TIME);
        conn.flush()?;
        Ok(())
    }

    pub fn grab_keyboard(&self, win: Window) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.conn.borrow();
        let _ = conn.sync();
        let focus_res = conn
            .set_input_focus(InputFocus::POINTER_ROOT, win, x11rb::CURRENT_TIME)?
            .check();
        let reply = conn
            .grab_keyboard(
                false,
                win,
                x11rb::CURRENT_TIME,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
            )?
            .reply()?;
        eprintln!(
            "[X11-GRAB-KBD] win=0x{:x} focus={:?} status={:?}",
            win, focus_res, reply.status
        );

        if reply.status != GrabStatus::SUCCESS && reply.status != GrabStatus::ALREADY_GRABBED {
            let _ = conn.ungrab_keyboard(x11rb::CURRENT_TIME);
            let _ = conn.sync();
            let reply2 = conn
                .grab_keyboard(
                    false,
                    win,
                    x11rb::CURRENT_TIME,
                    GrabMode::ASYNC,
                    GrabMode::ASYNC,
                )?
                .reply()?;
            eprintln!("[X11-GRAB-KBD] retry status={:?}", reply2.status);
        }
        conn.flush()?;
        Ok(())
    }

    pub fn ungrab_keyboard(&self) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.conn.borrow();
        let _ = conn.ungrab_keyboard(x11rb::CURRENT_TIME);
        conn.flush()?;
        Ok(())
    }

    pub fn get_window_position(&self, win: u32) -> Result<(i32, i32), Box<dyn std::error::Error>> {
        let conn = self.conn.borrow();
        let geo = conn.get_geometry(win)?.reply()?;
        Ok((geo.x as i32, geo.y as i32))
    }

    pub fn set_color_temp(&self, kelvin: Option<u32>) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.conn.borrow();
        let (sr, sg, sb) = match kelvin {
            Some(k) => kelvin_to_rgb_scales(k),
            None => (1.0, 1.0, 1.0),
        };

        let res = conn.randr_get_screen_resources_current(self.root)?.reply()?;
        for &crtc in &res.crtcs {
            let Ok(gamma_size) = conn.randr_get_crtc_gamma_size(crtc)?.reply() else {
                continue;
            };
            let n = gamma_size.size as usize;
            if n == 0 {
                continue;
            }
            let mut red = Vec::with_capacity(n);
            let mut green = Vec::with_capacity(n);
            let mut blue = Vec::with_capacity(n);
            let denom = (n - 1).max(1) as f64;

            for i in 0..n {
                let norm = i as f64 / denom;
                red.push((norm * sr * 65535.0).round().clamp(0.0, 65535.0) as u16);
                green.push((norm * sg * 65535.0).round().clamp(0.0, 65535.0) as u16);
                blue.push((norm * sb * 65535.0).round().clamp(0.0, 65535.0) as u16);
            }
            let _ = conn.randr_set_crtc_gamma(crtc, &red, &green, &blue);
        }
        conn.flush()?;
        Ok(())
    }
}
