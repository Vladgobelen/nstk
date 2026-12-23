//! Окно и кнопка — раздельно, кнопка строго через `nstk::button`.
//! `make_window()` создаёт окно, `make_button()` — `Button` из
//! `src/button/widget.rs`, затем `into_field()`.
//!
//! Запуск: cargo run --example button_only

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

/// Создать главное окно (без детей).
fn make_window(
    x11: &Rc<X11Backend>,
    x: i32,
    y: i32,
    w: u16,
    h: u16,
) -> Result<Field, Box<dyn std::error::Error>> {
    let mut win = Field::window_with_type(
        Rc::clone(x11),
        WindowType::Normal,
        true,
        x,
        y,
        w,
        h,
    )?;
    win.set_title("NSTK - Button only")?;
    win.set_bg(Some(Color::rgb(0x1E, 0x1E, 0x28)));
    Ok(win)
}

/// Создать кнопку строго через `Button`/`ButtonStyle`.
/// Возвращает `Field` (результат `Button::into_field`).
fn make_button(label: &str) -> Field {
    let btn = Button::new(
        0, 0, 200, 60,
        label,
        ButtonStyle::default(),
    );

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

    // ---- Окно ----
    let mut main = make_window(
        &x11,
        (sw - 800) / 2,
        (sh - 600) / 2,
        800,
        600,
    )?;

    // ---- Кнопка (через nstk::button) ----
    let button = make_button("Кнопка");
    main.add_child(button);

    main.show()?;
    main.invalidate(Invalidate::Recursive);

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let (w, h) = (main.w, main.h);
    main.layout(Rect::new(0, 0, w, h));
    main.render(&theme);
    main.clear_dirty();

    // ---- Цикл событий ----
    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);
    let mut grabbing = false;

    loop {
        let mut fds = [nix::poll::PollFd::new(
            unsafe { std::os::fd::BorrowedFd::borrow_raw(fd) },
            nix::poll::PollFlags::POLLIN,
        )];
        match nix::poll::poll(&mut fds, nix::poll::PollTimeout::NONE) {
            Ok(_) => {}
            Err(nix::errno::Errno::EINTR) => continue,
            Err(e) => return Err(format!("poll failed: {e}").into()),
        }

        while let Some(ev) = x11.poll_event()? {
            match ev {
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == main_id {
                        main.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::ConfigureNotify(e) => {
                    if Some(e.window) == main_id {
                        main.sync_geometry(
                            e.x as i32, e.y as i32,
                            e.width as i32, e.height as i32,
                        );
                        let (w, h) = (main.w, main.h);
                        main.layout(Rect::new(0, 0, w, h));
                    }
                }
                x11rb::protocol::Event::ButtonPress(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    last_mouse = (ax, ay);
                    if Some(e.event) == main_id {
                        let (lx, ly) = (ax - main.x, ay - main.y);
                        let is_drag = main.handle_press(lx, ly, e.detail);
                        if !is_drag {
                            if main.handle_click(lx, ly, e.detail) {
                                main.invalidate(Invalidate::SelfOnly);
                            }
                        }
                        if !grabbing {
                            if let Some(id) = main_id {
                                let _ = x11.grab_pointer(id);
                                grabbing = true;
                            }
                        }
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    let dx = ax - last_mouse.0;
                    let dy = ay - last_mouse.1;
                    last_mouse = (ax, ay);
                    if main.handle_motion(dx, dy, ax, ay) {
                        main.invalidate(Invalidate::SelfOnly);
                    } else if Some(e.event) == main_id || grabbing {
                        let (lx, ly) = (ax - main.x, ay - main.y);
                        if main.handle_hover(lx, ly) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    main.handle_release(e.detail, ax, ay, Some(&theme));
                    if grabbing {
                        let _ = x11.ungrab_pointer();
                        grabbing = false;
                    }
                    main.invalidate(Invalidate::SelfOnly);
                }
                _ => {}
            }
        }

        if main.is_dirty() {
            main.render(&theme);
            main.clear_dirty();
        }
    }
}