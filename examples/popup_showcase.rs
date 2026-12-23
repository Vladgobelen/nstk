//! Демонстрация виджета PopupMenu с разными параметрами.
//! ПКМ по каждому объекту открывает меню со своим набором настроек.
//!
//! Запуск: cargo run --example popup_showcase

use std::rc::Rc;
use std::sync::Arc;

use nstk::buffer::PixelBuffer;
use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::popup_menu::{PopupMenu, PopupMenuItem, PopupStyle};
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

fn make_box(x: i32, y: i32, w: i32, h: i32, label: &str, color: Color) -> Field {
    let mut f = Field::new(x, y, w, h);
    f.on_draw = Some(Rc::new(move |buf, area, _theme, alpha| {
        buf.fill_rounded_rect(area, (6, 6, 6, 6), apply_alpha(color, alpha));
        buf.draw_rounded_border(area, (6, 6, 6, 6), 1, apply_alpha(Color::WHITE, alpha));
    }));
    f.set_text(label);
    f.set_text_anchor(TextAnchor::Center { padding: 4 });
    f.set_text_size(12.0);
    f.set_text_color(Color::WHITE);
    f
}

fn dummy_icon(color: Color) -> Vec<u32> {
    let mut pixels = vec![0u32; 16 * 16];
    for y in 0..16 {
        for x in 0..16 {
            if x == 0 || x == 15 || y == 0 || y == 15 {
                pixels[y * 16 + x] = 0xFFFFFFFF;
            } else {
                pixels[y * 16 + x] = color.0;
            }
        }
    }
    pixels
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
        900,
        600,
    )?;
    main.set_title("NSTK - Popup Menu Showcase")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.on_draw = Some(Rc::new(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    ));

    let boxes_data = [
        ("1. Только пункты\n(дефолт)", Color::rgb(0x30, 0x80, 0x30), 50, 50),
        ("2. Плюс размеры\n(width, item_h)", Color::rgb(0x80, 0x80, 0x30), 300, 50),
        ("3. Плюс стиль\n(цвета фона)", Color::rgb(0x80, 0x30, 0x80), 550, 50),
        ("4. Плюс иконки\nи шорткаты", Color::rgb(0x30, 0x80, 0x80), 50, 250),
        ("5. Всё вместе\n(разные углы окна и кнопок)", Color::rgb(0x80, 0x30, 0x30), 300, 250),
    ];

    let mut buttons = Vec::new();
    for (label, color, x, y) in boxes_data {
        let f = make_box(x, y, 200, 80, label, color);
        main.add_child(f);
        buttons.push((x, y));
    }

    main.show()?;
    main.invalidate(Invalidate::Recursive);

    let build_menu = |index: usize| -> PopupMenu {
        match index {
            0 => {
                let items = vec![
                    PopupMenuItem::new("Открыть", || println!("1: Открыть")),
                    PopupMenuItem::new("Сохранить", || println!("1: Сохранить")),
                    PopupMenuItem::new("Выйти", || println!("1: Выйти")),
                ];
                PopupMenu::new(items)
            }
            1 => {
                let items = vec![
                    PopupMenuItem::new("Открыть", || println!("2: Открыть")),
                    PopupMenuItem::new("Сохранить", || println!("2: Сохранить")),
                    PopupMenuItem::new("Выйти", || println!("2: Выйти")),
                ];
                PopupMenu::new(items).with_width(200).with_item_size(30, 8)
            }
            2 => {
                let items = vec![
                    PopupMenuItem::new("Открыть", || println!("3: Открыть")),
                    PopupMenuItem::new("Сохранить", || println!("3: Сохранить")),
                    PopupMenuItem::new("Выйти", || println!("3: Выйти")),
                ];
                PopupMenu::new(items).with_style(PopupStyle {
                    bg: Color::rgb(0x50, 0x20, 0x40),
                    bg_hover: Color::rgb(0x80, 0x30, 0x60),
                    bg_pressed: Color::rgb(0x60, 0x20, 0x50),
                    text_color: Color::rgb(0xFF, 0xD0, 0xE0),
                    border: Color::rgb(0xA0, 0x50, 0x80),
                    ..Default::default()
                })
            }
            3 => {
                let items = vec![
                    PopupMenuItem::new("Открыть", || println!("4: Открыть"))
                        .with_icon(16, 16, dummy_icon(Color::rgb(0x30, 0x80, 0x30)))
                        .with_shortcut("Ctrl+O"),
                    PopupMenuItem::new("Сохранить", || println!("4: Сохранить"))
                        .with_icon(16, 16, dummy_icon(Color::rgb(0x30, 0x30, 0x80)))
                        .with_shortcut("Ctrl+S"),
                    PopupMenuItem::new("Выйти", || println!("4: Выйти"))
                        .with_icon(16, 16, dummy_icon(Color::rgb(0x80, 0x30, 0x30)))
                        .with_shortcut("Alt+F4"),
                ];
                PopupMenu::new(items).with_width(220).with_item_size(36, 6)
            }
            4 => {
                let items = vec![
                    PopupMenuItem::new("Новый файл", || println!("5: Новый файл"))
                        .with_icon(16, 16, dummy_icon(Color::rgb(0x30, 0xFF, 0x30)))
                        .with_shortcut("Ctrl+N"),
                    PopupMenuItem::new("Открыть", || println!("5: Открыть"))
                        .with_icon(16, 16, dummy_icon(Color::rgb(0x30, 0x30, 0xFF)))
                        .with_shortcut("Ctrl+O"),
                    PopupMenuItem::separator(),
                    PopupMenuItem::new("Сохранить как...", || println!("5: Сохранить как"))
                        .with_icon(16, 16, dummy_icon(Color::rgb(0xFF, 0xFF, 0x30)))
                        .with_shortcut("Ctrl+Shift+S"),
                    PopupMenuItem::separator(),
                    PopupMenuItem::new("Выйти", || println!("5: Выйти"))
                        .with_icon(16, 16, dummy_icon(Color::rgb(0xFF, 0x30, 0x30)))
                        .with_shortcut("Alt+F4"),
                ];
                PopupMenu::new(items)
                    .with_width(260)
                    .with_height(240)
                    .with_item_size(32, 4)
                    .with_style(PopupStyle {
                        bg: Color::rgb(0x20, 0x25, 0x30),
                        bg_hover: Color::rgb(0x40, 0x80, 0xC0),
                        bg_pressed: Color::rgb(0x30, 0x60, 0x90),
                        text_color: Color::rgb(0xE0, 0xE0, 0xF0),
                        border: Color::rgb(0x60, 0x70, 0x80),
                        border_hover: Color::rgb(0xFF, 0xFF, 0xFF),
                        border_width: 2,
                        
                        // ОКНО: скруглено только TL и BR
                        window_radius: (16, 0, 16, 0),
                        
                        // КНОПКИ: скруглены только TR и BL
                        item_radius: (0, 8, 0, 8),
                        
                        text_anchor: TextAnchor::TopLeft { padding: 8 },
                    })
            }
            _ => unreachable!(),
        }
    };

    let mut menu = build_menu(0);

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
            if menu.handle_event(&ev, &theme) {
                continue;
            }

            match ev {
                x11rb::protocol::Event::ButtonPress(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);

                    if e.detail == 3 {
                        let mut hit_idx = None;
                        for (i, (bx, by)) in buttons.iter().enumerate() {
                            if ax >= main.x + bx && ax < main.x + bx + 200
                                && ay >= main.y + by && ay < main.y + by + 80
                            {
                                hit_idx = Some(i);
                                break;
                            }
                        }

                        if let Some(idx) = hit_idx {
                            menu = build_menu(idx);
                            menu.open(Rc::clone(&x11), ax, ay, screen_rect)?;
                        }
                        continue;
                    }

                    if Some(e.event) == main_id {
                        let (lx, ly) = (ax - main.x, ay - main.y);
                        let _ = main.handle_press(lx, ly, e.detail);
                        if main.handle_click(lx, ly, e.detail) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    if Some(e.event) == main_id {
                        let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                        let (lx, ly) = (ax - main.x, ay - main.y);
                        if main.handle_hover(lx, ly) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    main.handle_release(e.detail);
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
            main.render(&theme);
            main.clear_dirty();
        }
    }
}