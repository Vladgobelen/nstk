//! Демо виджета PopupMenu с отладкой.
//! Запуск: cargo run --example static_menu

use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use nstk::buffer::PixelBuffer;
use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::popup_menu::{MenuActionKind, PopupMenu, PopupMenuItem};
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
    main.set_title("NSTK - Popup Menu")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    );
    main.set_text("ПКМ — открыть меню");
    main.set_text_anchor(TextAnchor::Center { padding: 4 });
    main.set_text_size(14.0);
    main.set_text_color(Color::WHITE);

    let items = vec![
        PopupMenuItem::new(
            "Разблокировать",
            MenuActionKind::Run("[Action] Разблокировать".into()),
        ),
        PopupMenuItem::new(
            "Заблокировать",
            MenuActionKind::Run("[Action] Заблокировать".into()),
        ),
        PopupMenuItem::new("Выйти", MenuActionKind::Run("[Action] Выйти".into())),
    ];
    let mut menu = PopupMenu::new(items).with_executor(|act| {
        if let MenuActionKind::Run(msg) = act {
            println!("{msg}");
        }
    });

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let fd = x11.as_raw_fd();
    let main_id = main.window_id();

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.render(&theme);
    main.clear_dirty();
    main.show()?;

    let mut loop_count = 0u64;
    let mut render_count = 0u64;
    let mut last_report = Instant::now();

    loop {
        loop_count += 1;

        if last_report.elapsed().as_secs() >= 1 {
            eprintln!(
                "[STAT] loops/sec={}, renders/sec={}, is_dirty={}",
                loop_count,
                render_count,
                main.is_dirty()
            );
            loop_count = 0;
            render_count = 0;
            last_report = Instant::now();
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

        while let Some(ev) = x11.poll_event()? {
            let t_ev = Instant::now();
            let ev_name = format!("{:?}", ev);

            // 1. Меню
            if menu.handle_event(&ev, &theme) {
                eprintln!(
                    "[EVENT] {} handled by MENU (t={:?})",
                    &ev_name[..20.min(ev_name.len())],
                    t_ev.elapsed()
                );
                continue;
            }

            // 2. Главное окно
            match ev {
                x11rb::protocol::Event::ButtonPress(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    if e.detail == 3 {
                        menu.open(Rc::clone(&x11), ax, ay, screen_rect)?;
                        continue;
                    }
                    if Some(e.event) == main_id {
                        let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                        let _ = main.handle_press(lx, ly, e.detail);
                        if main.handle_click(lx, ly, e.detail) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    if Some(e.event) == main_id {
                        let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                        if main.handle_hover(lx, ly) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    main.handle_release(e.detail, ax, ay, Some(&theme));
                }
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
                    }
                }
                _ => {}
            }
        }

        if main.is_dirty() {
            let t_render = Instant::now();
            main.render(&theme);
            main.clear_dirty();
            render_count += 1;
            eprintln!("[RENDER] main took {:?}", t_render.elapsed());
        }
    }
}
