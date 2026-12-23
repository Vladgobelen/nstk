//! Одна кнопка в центре: встроенные `set_on_click` и `set_on_release`.

use std::os::fd::BorrowedFd;
use std::rc::Rc;
use std::sync::Arc;

use nstk::buffer::PixelBuffer;
use nstk::color::Color;
use nstk::field::anchor::Anchor;
use nstk::field::{apply_alpha, Field, Invalidate, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;
use nstk::{Button, ButtonStyle};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100,
        100,
        800,
        600,
    )?;
    main.set_title("NSTK - One Button OK")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));

    main.set_on_draw(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    );

    let mut btn = Button::new(0, 0, 200, 40, "Кнопка", ButtonStyle::default());
    btn.set_on_click(|f, x, y, b| {
        println!("[PRESS] Кнопка нажата at ({}, {}) button={}", x, y, b);
        f.set_text("Нажато!");
    });
    btn.set_on_release(|f, x, y, b| {
        println!("[RELEASE] Кнопка отжата at ({}, {}) button={}", x, y, b);
        f.set_text("Отжато!");
    });

    let mut field = btn.into_field();
    field.set_anchor(Anchor::CENTER);
    field.set_offset_px(0, 0);
    field.set_text_size(13.0);
    main.add_child(field);

    main.show()?;

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.clear_dirty();

    loop {
        loop {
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
                                e.x as i32,
                                e.y as i32,
                                e.width as i32,
                                e.height as i32,
                            );
                            main.layout(Rect::new(0, 0, main.w, main.h));
                            main.invalidate(Invalidate::Recursive);
                        }
                    }
                    x11rb::protocol::Event::ButtonPress(e) => {
                        let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                        last_mouse = (ax, ay);
                        if Some(e.event) == main_id {
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                            let is_drag = main.handle_press(lx, ly, e.detail);
                            if !is_drag {
                                let _ = main.handle_click(lx, ly, e.detail);
                            }
                            main.invalidate(Invalidate::Recursive);
                        }
                    }
                    x11rb::protocol::Event::MotionNotify(e) => {
                        let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                        let dx = ax - last_mouse.0;
                        let dy = ay - last_mouse.1;
                        last_mouse = (ax, ay);
                        if main.handle_motion(dx, dy, ax, ay) {
                            main.invalidate(Invalidate::Recursive);
                        } else if Some(e.event) == main_id {
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                            if main.handle_hover(lx, ly) {
                                main.invalidate(Invalidate::Recursive);
                            }
                        }
                    }
                    x11rb::protocol::Event::ButtonRelease(e) => {
                        let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                        main.handle_release(e.detail, ax, ay, Some(&theme));
                        main.invalidate(Invalidate::Recursive);
                    }
                    _ => {}
                }
            }

            if !main.is_dirty() {
                break;
            }
            main.render(&theme);
            main.clear_dirty();
        }

        let mut fds = [nix::poll::PollFd::new(
            unsafe { BorrowedFd::borrow_raw(fd) },
            nix::poll::PollFlags::POLLIN,
        )];
        match nix::poll::poll(&mut fds, nix::poll::PollTimeout::NONE) {
            Ok(_) => {}
            Err(nix::errno::Errno::EINTR) => continue,
            Err(e) => return Err(format!("poll failed: {e}").into()),
        }
    }
}
