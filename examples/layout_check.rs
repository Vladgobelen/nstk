//! Проверка: воспроизводит ровно то, что делает `wow` (SetSize → SetPoint →
//! apply_geometry), с реакцией на нажатие и отжатие кнопки.
//!
//! Запуск: cargo run --example layout_check

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::anchor::Anchor;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);
    let screen_rect = Rect::new(0, 0, sw, sh);

    // ============================================================
    // 1. Root-окно TestFrame
    // ============================================================
    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::PopupMenu,
        false,
        (sw - 800) / 2,
        (sh - 600) / 2,
        800,
        600,
    )?;
    main.set_title("nstk - layout_check")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_bg(Some(Color::rgb(0x28, 0x28, 0x50)));

    main.set_size(400, 300);
    main.apply_geometry()?;

    main.set_anchor(Anchor::CENTER);
    main.set_offset_px(0, 0);
    main.apply_geometry()?;

    // ============================================================
    // 2. Кнопка TestButton
    // ============================================================
    let mut btn = Field::new(0, 0, 100, 100);
    btn.set_bg(Some(Color::rgb(0x40, 0x80, 0x40)));
    btn.set_bg_hover(Some(Color::rgb(0x50, 0x98, 0x50)));
    btn.set_bg_pressed(Some(Color::rgb(0x28, 0x55, 0x28)));
    btn.set_border(Some(Color::rgb(0x80, 0xC0, 0x80)));
    btn.set_border_hover(Some(Color::WHITE));
    btn.set_border_pressed(Some(Color::rgb(0xFF, 0xE0, 0x40)));
    btn.set_border_width(1);
    btn.set_text("Button");
    btn.set_text_anchor(TextAnchor::Center { padding: 4 });
    btn.set_text_size(13.0);
    btn.set_text_color(Color::WHITE);

    btn.set_size(200, 60);
    btn.set_anchor(Anchor::CENTER);
    btn.set_offset_px(0, 0);
    btn.apply_geometry()?;

    let clicked = Rc::new(Cell::new(false));
    let clicked_cb = Rc::clone(&clicked);
    btn.set_on_click(move |f, x, y, b| {
        eprintln!("[PRESS] button at ({},{}) button={}", x, y, b);
        clicked_cb.set(true);
        f.set_text("PRESSED!");
        f.invalidate(Invalidate::SelfOnly);
    });

    let btn_idx = main.add_child(btn);

    // ============================================================
    // 3. Жёлтая метка TestLabel (широкая, внутри верхнего края окна)
    // ============================================================
    let mut label = Field::new(0, 0, 200, 28);
    label.set_text("Hello, wow!");
    label.set_text_anchor(TextAnchor::Center { padding: 2 });
    label.set_text_size(14.0);
    label.set_text_color(Color::rgb(0xFF, 0xE0, 0x40));

    label.set_anchor(Anchor::TOP_CENTER);
    label.set_offset_px(0, 10);
    label.apply_geometry()?;

    main.add_child(label);

    // ============================================================
    // 4. Фиолетовый квадрат TestTexture
    // ============================================================
    let mut tex = Field::new(0, 0, 32, 32);
    tex.set_bg(Some(Color::rgb(0x80, 0x40, 0xC0)));
    tex.set_border(Some(Color::rgb(0xC0, 0x80, 0xFF)));
    tex.set_border_width(1);
    tex.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x80, 0x40, 0xC0), alpha));
    });

    tex.set_anchor(Anchor::BOTTOM_RIGHT);
    tex.set_offset_px(-10, -10);
    tex.apply_geometry()?;

    main.add_child(tex);

    // ============================================================
    // 5. Показать окно и запустить цикл
    // ============================================================
    main.show()?;

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.render(&theme);
    main.clear_dirty();

    // ============================================================
    // 6. Цикл событий
    // ============================================================
    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);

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
                        let was_pressed = main
                            .child(btn_idx)
                            .map(|c| c.is_pressed())
                            .unwrap_or(false);
                        main.handle_release(e.detail, ax, ay, Some(&theme));
                        if was_pressed {
                            if let Some(b) = main.child_mut(btn_idx) {
                                eprintln!("[RELEASE] button released");
                                b.set_text("RELEASED!");
                            }
                        }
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
