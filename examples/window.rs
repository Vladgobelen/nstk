//! Тест всех типов окон EWMH.
//! Запуск: cargo run --example window

use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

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
    main.set_title("NSTK - Main Window")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.on_draw = Some(Box::new(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x20, 0x20, 0x20), alpha));
    }));
    main.set_text("Окна: разные EWMH-типы");
    main.set_text_anchor(TextAnchor::TopLeft { padding: 10 });
    main.set_text_size(16.0);
    main.set_text_color(Color::WHITE);

    let types: Vec<(WindowType, bool, Color)> = vec![
        (WindowType::Normal, true, Color::rgb(0x40, 0x60, 0x80)),
        (WindowType::Dialog, true, Color::rgb(0x60, 0x40, 0x80)),
        (WindowType::Utility, true, Color::rgb(0x40, 0x80, 0x60)),
        (WindowType::Splash, false, Color::rgb(0x50, 0x50, 0x50)),
        (WindowType::Desktop, false, Color::rgb(0x30, 0x30, 0x30)),
        (WindowType::Dock, false, Color::rgb(0x80, 0x40, 0x40)),
        (WindowType::Toolbar, false, Color::rgb(0x80, 0x80, 0x40)),
        (WindowType::Menu, false, Color::rgb(0x80, 0x40, 0x80)),
        (WindowType::PopupMenu, false, Color::rgb(0x40, 0x80, 0x80)),
        (WindowType::DropdownMenu, false, Color::rgb(0x80, 0x80, 0x80)),
        (WindowType::Tooltip, false, Color::rgb(0x80, 0x80, 0x40)),
        (WindowType::Notification, false, Color::rgb(0x80, 0x40, 0x80)),
        (WindowType::Combo, false, Color::rgb(0x40, 0x40, 0x80)),
        (WindowType::Dnd, false, Color::rgb(0x80, 0x80, 0x80)),
    ];

    let mut fields: Vec<Field> = Vec::new();
    let mut f0: Option<Field> = None;

    for (i, (kind, decorated, color)) in types.iter().enumerate() {
        let col = (i % 5) as i32;
        let row = (i / 5) as i32;
        let x = 20 + col * 150;
        let y = 40 + row * 90;

        let mut f = Field::window_with_type(
            Rc::clone(&x11), *kind, *decorated, x, y, 140, 70,
        )?;

        let kind_name = format!("{:?}", kind);
        let _ = f.set_title(&format!("NSTK - {}", kind_name));

        let color_copy = *color;
        f.on_draw = Some(Box::new(move |buf, area, _theme, alpha| {
            buf.fill_rect(area, apply_alpha(color_copy, alpha));
        }));
        f.set_text(&kind_name);
        f.set_text_anchor(TextAnchor::Center { padding: 4 });
        f.set_text_size(10.0);
        f.set_text_color(Color::WHITE);
        f.show()?;
        f.invalidate(Invalidate::Recursive);

        if i == 0 {
            f0 = Some(f);
        } else {
            fields.push(f);
        }
    }

    let kinds = [
        WindowType::Normal, WindowType::Dialog, WindowType::Dock,
        WindowType::PopupMenu, WindowType::Tooltip, WindowType::Notification,
    ];
    let labels = ["Normal", "Dialog", "Dock", "PopupMenu", "Tooltip", "Notif"];

    let btn_start_y = 520;
    for (i, (kind, label)) in kinds.iter().zip(labels.iter()).enumerate() {
        let x = 20 + (i as i32) * 128;
        let mut btn = Field::new(x, btn_start_y, 120, 32);
        btn.on_draw = Some(Box::new(|buf, area, _theme, alpha| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x50, 0x50, 0x50), alpha));
        }));
        btn.set_text(*label);
        btn.set_text_anchor(TextAnchor::Center { padding: 4 });
        btn.set_text_size(12.0);
        btn.set_text_color(Color::WHITE);
        let kind_copy = *kind;
        btn.set_on_click(move |f, _x, _y, _b| {
            eprintln!("[btn] set_type {:?}", kind_copy);
            let _ = f.set_window_type(kind_copy);
            let _ = f.apply_geometry();
            f.invalidate(Invalidate::Recursive);
        });
        main.add_child(btn);
    }

    main.show()?;
    main.invalidate(Invalidate::Recursive);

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
                    if Some(e.window) == main_id {
                        main.invalidate(Invalidate::SelfOnly);
                    }
                    for f in &mut fields {
                        if Some(e.window) == f.window_id() {
                            f.invalidate(Invalidate::Recursive);
                        }
                    }
                    if let Some(f) = &mut f0 {
                        if Some(e.window) == f.window_id() {
                            f.invalidate(Invalidate::Recursive);
                        }
                    }
                }
                x11rb::protocol::Event::ConfigureNotify(e) => {
                    let (ex, ey) = (e.x as i32, e.y as i32);
                    let (ew, eh) = (e.width as i32, e.height as i32);
                    if Some(e.window) == main_id {
                        main.sync_geometry(ex, ey, ew, eh);
                        eprintln!(
                            "[configure] main -> ({}, {}, {}x{})",
                            ex, ey, ew, eh
                        );
                    }
                    for f in &mut fields {
                        if Some(e.window) == f.window_id() {
                            f.sync_geometry(ex, ey, ew, eh);
                        }
                    }
                    if let Some(f) = &mut f0 {
                        if Some(e.window) == f.window_id() {
                            f.sync_geometry(ex, ey, ew, eh);
                        }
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
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    let dx = ax - last_mouse.0;
                    let dy = ay - last_mouse.1;
                    last_mouse = (ax, ay);
                    if main.handle_motion(dx, dy) {
                        main.invalidate(Invalidate::SelfOnly);
                    } else if Some(e.event) == main_id {
                        let (lx, ly) = (ax - main.x, ay - main.y);
                        if main.handle_hover(lx, ly) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    main.handle_release(e.detail);
                }
                _ => {}
            }
        }

        if main.is_dirty() {
            main.render(None, 0, 0, 1.0, &theme);
            main.clear_dirty();
        }
        for f in &mut fields {
            if f.is_dirty() {
                f.render(None, 0, 0, 1.0, &theme);
                f.clear_dirty();
            }
        }
        if let Some(f) = &mut f0 {
            if f.is_dirty() {
                f.render(None, 0, 0, 1.0, &theme);
                f.clear_dirty();
            }
        }
    }
}