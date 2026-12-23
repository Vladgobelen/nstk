//! Демо скруглений кнопок с рабочим hover и pressed на каждой кнопке.
//!
//! Запуск: cargo run --example button_demo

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

fn lighten(c: Color, d: i16) -> Color {
    let a = ((c.0 >> 24) & 0xFF) as u8;
    let r = (((c.0 >> 16) & 0xFF) as i16 + d).clamp(0, 255) as u8;
    let g = (((c.0 >> 8) & 0xFF) as i16 + d).clamp(0, 255) as u8;
    let b = ((c.0 & 0xFF) as i16 + d).clamp(0, 255) as u8;
    Color::rgba(r, g, b, a)
}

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
    main.set_title("NSTK - Rounded Buttons")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));

    main.set_on_draw(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    );

    let buttons_data = [
        ("0 (по умолчанию)", (0, 0, 0, 0), Color::rgb(0x80, 0x30, 0x30)),
        ("4 (все)", (4, 4, 4, 4), Color::rgb(0x30, 0x60, 0x80)),
        ("8 (все)", (8, 8, 8, 8), Color::rgb(0x30, 0x80, 0x30)),
        ("16 (все)", (16, 16, 16, 16), Color::rgb(0x80, 0x60, 0x30)),
        ("Круг", (30, 30, 30, 30), Color::rgb(0x60, 0x30, 0x80)),
        ("TL/BR = 16", (16, 0, 16, 0), Color::rgb(0x80, 0x30, 0x60)),
        ("TR/BL = 16", (0, 16, 0, 16), Color::rgb(0x30, 0x80, 0x60)),
        ("Только левые", (16, 0, 0, 16), Color::rgb(0x60, 0x60, 0x80)),
    ];

    let start_y = 50;
    let spacing_y = 60;
    let btn_w = 200;
    let btn_h = 40;

    for (i, (label, radius, bg)) in buttons_data.iter().enumerate() {
        let style = ButtonStyle {
            bg: *bg,
            bg_hover: lighten(*bg, 28),
            bg_pressed: lighten(*bg, -32),
            text: Color::WHITE,
            border: Some(Color::rgb(0x80, 0x80, 0x80)),
            border_hover: Some(Color::WHITE),
            border_pressed: Some(Color::rgb(0xA0, 0xD0, 0xFF)),
            border_width: 1,
            border_radius: *radius,
        };

        let name = label.to_string();
        let mut btn = Button::new(0, 0, btn_w, btn_h, *label, style);
        btn.set_on_click(move |_f, x, y, b| {
            println!("[CLICK] '{}' at ({}, {}) button={}", name, x, y, b);
        });

        let mut field = btn.into_field();
        field.set_anchor(Anchor::TOP_CENTER);
        field.set_offset_px(0, start_y + (i as i32) * spacing_y);
        field.set_text_size(13.0);
        field.set_text_color(Color::WHITE);

        main.add_child(field);
    }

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
                            let (ex, ey) = (e.x as i32, e.y as i32);
                            let (ew, eh) = (e.width as i32, e.height as i32);
                            main.sync_geometry(ex, ey, ew, eh);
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
                            if !is_drag && main.handle_click(lx, ly, e.detail) {
                                main.invalidate(Invalidate::Recursive);
                            }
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
