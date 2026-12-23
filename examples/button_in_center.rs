//! Окно + готовая кнопка `nstk::Button` в центре.
//!
//! Запуск: cargo run --example button_in_center

use std::rc::Rc;
use std::sync::Arc;

use nstk::button::{Button, ButtonStyle};
use nstk::color::Color;
use nstk::field::anchor::Anchor;
use nstk::field::{Field, Invalidate, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

fn button_center(label: &str) -> Field {
    let mut btn = Button::new(0, 0, 200, 60, label, ButtonStyle::default());
    btn.set_on_click(|f, x, y, b| {
        println!("[PRESS] Кнопка нажата at ({}, {}) button={}", x, y, b);
        f.set_text("Нажато!");
    });
    let mut field = btn.into_field();
    field.set_anchor(Anchor::CENTER);
    field.set_offset_px(0, 0);
    field.set_text_size(14.0);
    field
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);

    let mut win = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        (sw - 800) / 2,
        (sh - 600) / 2,
        800,
        600,
    )?;
    win.set_title("NSTK - Button in center")?;
    win.set_bg(Some(Color::rgb(0x1E, 0x1E, 0x28)));

    let btn_idx = win.add_child(button_center("Кнопка"));

    win.show()?;

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let (w, h) = (win.w, win.h);
    win.layout(Rect::new(0, 0, w, h));
    win.clear_dirty();

    let fd = x11.as_raw_fd();
    let win_id = win.window_id();
    let mut last_mouse = (0i32, 0i32);

    loop {
        loop {
            while let Some(ev) = x11.poll_event()? {
                match ev {
                    x11rb::protocol::Event::Expose(e) => {
                        if Some(e.window) == win_id {
                            win.invalidate(Invalidate::Recursive);
                        }
                    }
                    x11rb::protocol::Event::ConfigureNotify(e) => {
                        if Some(e.window) == win_id {
                            win.sync_geometry(
                                e.x as i32,
                                e.y as i32,
                                e.width as i32,
                                e.height as i32,
                            );
                            let (w, h) = (win.w, win.h);
                            win.layout(Rect::new(0, 0, w, h));
                            win.invalidate(Invalidate::Recursive);
                        }
                    }
                    x11rb::protocol::Event::ButtonPress(e) => {
                        let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                        last_mouse = (ax, ay);
                        if Some(e.event) == win_id {
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                            let is_drag = win.handle_press(lx, ly, e.detail);
                            if !is_drag {
                                let _ = win.handle_click(lx, ly, e.detail);
                            }
                            win.invalidate(Invalidate::Recursive);
                        }
                    }
                    x11rb::protocol::Event::MotionNotify(e) => {
                        let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                        let dx = ax - last_mouse.0;
                        let dy = ay - last_mouse.1;
                        last_mouse = (ax, ay);
                        if win.handle_motion(dx, dy, ax, ay) {
                            win.invalidate(Invalidate::Recursive);
                        } else if Some(e.event) == win_id {
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                            if win.handle_hover(lx, ly) {
                                win.invalidate(Invalidate::Recursive);
                            }
                        }
                    }
                    x11rb::protocol::Event::ButtonRelease(e) => {
                        let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                        let was_pressed = win
                            .child(btn_idx)
                            .map(|c| c.is_pressed())
                            .unwrap_or(false);
                        win.handle_release(e.detail, ax, ay, Some(&theme));
                        if was_pressed {
                            if let Some(btn) = win.child_mut(btn_idx) {
                                println!("[RELEASE] Кнопка отжата button={}", e.detail);
                                btn.set_text("Отжато!");
                            }
                        }
                        win.invalidate(Invalidate::Recursive);
                    }
                    _ => {}
                }
            }

            if !win.is_dirty() {
                break;
            }
            win.render(&theme);
            win.clear_dirty();
        }

        let mut fds = [nix::poll::PollFd::new(
            unsafe { std::os::fd::BorrowedFd::borrow_raw(fd) },
            nix::poll::PollFlags::POLLIN,
        )];
        match nix::poll::poll(&mut fds, nix::poll::PollTimeout::NONE) {
            Ok(_) => {}
            Err(nix::errno::Errno::EINTR) => continue,
            Err(e) => return Err(format!("poll failed: {e}").into()),
        }
    }
}
