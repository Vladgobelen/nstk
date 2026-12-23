//! Тест всех типов окон EWMH.
//! Запуск: cargo run --example window

use std::cell::Cell;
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

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    // Главное окно ставим ниже сетки тестовых окон, чтобы оно их не перекрывало.
    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        40,
        390,
        840,
        150,
    )?;
    main.set_title("NSTK - Main Window")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x20, 0x20, 0x20), alpha));
    });
    main.set_text("Сверху — 14 отдельных окон разных EWMH-типов. Кнопки ниже меняют тип этого окна:");
    main.set_text_anchor(TextAnchor::TopLeft { padding: 12 });
    main.set_text_size(14.0);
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
        let x = 40 + col * 170;
        let y = 40 + row * 105;

        let mut f = Field::window_with_type(
            Rc::clone(&x11), *kind, *decorated, x, y, 150, 70,
        )?;

        let kind_name = format!("{:?}", kind);
        let _ = f.set_title(&format!("NSTK - {}", kind_name));

        let color_copy = *color;
        f.set_on_draw(move |buf, area, _theme, alpha| {
            buf.fill_rect(area, apply_alpha(color_copy, alpha));
        });
        f.set_text(&kind_name);
        f.set_text_anchor(TextAnchor::Center { padding: 6 });
        f.set_text_size(0.0);
        f.set_text_one_line(true);
        f.set_text_color(Color::WHITE);
        f.layout(Rect::new(0, 0, f.w, f.h));
        f.render(&theme);
        f.clear_dirty();
        f.show()?;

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

    let pending_type = Rc::new(Cell::new(None::<WindowType>));

    let btn_start_y = 70;
    for (i, (kind, label)) in kinds.iter().zip(labels.iter()).enumerate() {
        let x = 16 + (i as i32) * 136;
        let mut btn = Field::new(x, btn_start_y, 126, 36);
        btn.set_on_draw(|buf, area, _theme, alpha| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x50, 0x50, 0x50), alpha));
        });
        btn.set_text(*label);
        btn.set_text_anchor(TextAnchor::Center { padding: 4 });
        btn.set_text_size(12.0);
        btn.set_text_color(Color::WHITE);
        let kind_copy = *kind;
        let pt = Rc::clone(&pending_type);
        btn.set_on_click(move |_btn, _x, _y, _b| {
            eprintln!("[btn] set_type {:?}", kind_copy);
            pt.set(Some(kind_copy));
        });
        main.add_child(btn);
    }

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.render(&theme);
    main.clear_dirty();
    main.show()?;

    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);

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
                        main.layout(Rect::new(0, 0, main.w, main.h));
                    }
                    for f in &mut fields {
                        if Some(e.window) == f.window_id() {
                            f.sync_geometry(ex, ey, ew, eh);
                            f.layout(Rect::new(0, 0, f.w, f.h));
                        }
                    }
                    if let Some(f) = &mut f0 {
                        if Some(e.window) == f.window_id() {
                            f.sync_geometry(ex, ey, ew, eh);
                            f.layout(Rect::new(0, 0, f.w, f.h));
                        }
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
                }
                _ => {}
            }
        }

        if let Some(new_kind) = pending_type.take() {
            let _ = main.hide();
            let _ = main.set_window_type(new_kind);
            let _ = main.apply_geometry();
            main.invalidate(Invalidate::Recursive);
            main.render(&theme);
            main.clear_dirty();
            let _ = main.show();
        }

        if main.is_dirty() {
            main.render(&theme);
            main.clear_dirty();
        }
        for f in &mut fields {
            if f.is_dirty() {
                f.render(&theme);
                f.clear_dirty();
            }
        }
        if let Some(f) = &mut f0 {
            if f.is_dirty() {
                f.render(&theme);
                f.clear_dirty();
            }
        }
    }
}
