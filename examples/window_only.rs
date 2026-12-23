//! Только окно: X11Backend + Field::window_with_type + show.
//! Ни кнопок, ни виджетов. Фон — через on_draw (как в button_demo.rs).
//!
//! Запуск: cargo run --example window_only

use std::rc::Rc;
use std::sync::Arc;

use nstk::buffer::PixelBuffer;
use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    // ---- Окно ----
    let mut win = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100, 100, 800, 600,
    )?;
    win.set_title("NSTK - Window only")?;
    win.set_clamp_to_screen(true);
    win.set_bounds(Some(screen_rect));

    // Фон — через on_draw, как в button_demo.rs.
    win.on_draw = Some(Rc::new(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    ));

    win.show()?;
    win.invalidate(Invalidate::Recursive);

    // ---- Шрифт + тема ----
    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    // ---- Layout + первый render ----
    let local_rect = Rect::new(0, 0, win.w, win.h);
    win.layout(local_rect);
    win.render(&theme);
    win.clear_dirty();

    // ---- Цикл событий ----
    let fd = x11.as_raw_fd();
    let win_id = win.window_id();

    loop {
        let mut fds = [nix::poll::PollFd::new(
            unsafe { std::os::fd::BorrowedFd::borrow_raw(fd) },
            nix::poll::PollFlags::POLLIN,
        )];
        match nix::poll::poll(&mut fds, nix::poll::PollTimeout::NONE) {
            Ok(0) => {}
            Ok(_) => {}
            Err(nix::errno::Errno::EINTR) => continue,
            Err(e) => return Err(format!("poll failed: {e}").into()),
        }

        while let Some(ev) = x11.poll_event()? {
            match ev {
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == win_id {
                        win.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::ConfigureNotify(e) => {
                    if Some(e.window) == win_id {
                        let (ex, ey) = (e.x as i32, e.y as i32);
                        let (ew, eh) = (e.width as i32, e.height as i32);
                        win.sync_geometry(ex, ey, ew, eh);
                    }
                }
                _ => {}
            }
        }

        if win.is_dirty() {
            win.render(&theme);
            win.clear_dirty();
        }
    }
}