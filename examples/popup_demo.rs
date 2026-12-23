//! Демо: попап с кнопками, текст которых изначально НЕ влезает в ширину.
//! Тулкит сам подгоняет размер шрифта (text_fit / one_line).
//!
//! Запуск: cargo run --example popup_demo

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use nstk::buffer::PixelBuffer;
use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

const ITEM_H: i32 = 40;
// Узкая кнопка: три слова при 12–14px точно не влезут.
const POPUP_W: i32 = 140;
const POPUP_PAD: i32 = 4;
const ITEM_PAD: i32 = 4;

fn menu_item(
    label: String,
    index: usize,
    action: Rc<RefCell<Option<usize>>>,
    one_line: bool,
) -> Field {
    let mut f = Field::new(
        POPUP_PAD,
        POPUP_PAD + index as i32 * ITEM_H,
        POPUP_W - 2 * POPUP_PAD,
        ITEM_H,
    );

    let hover = Rc::new(Cell::new(false));
    let h = Rc::clone(&hover);
    f.on_draw = Some(Rc::new(
        move |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            let c = if h.get() {
                Color::rgb(0x3A, 0x5A, 0x8A)
            } else {
                Color::rgb(0x2A, 0x2A, 0x38)
            };
            buf.fill_rounded_rect(area, (3, 3, 3, 3), apply_alpha(c, alpha));
        },
    ));

    let h = Rc::clone(&hover);
    f.set_on_hover(move |field, _x, _y| {
        let inside = field.hovered;
        if h.get() != inside {
            h.set(inside);
            true
        } else {
            false
        }
    });

    f.set_text(&label);
    f.set_text_anchor(TextAnchor::Center { padding: ITEM_PAD });
    f.set_text_color(Color::WHITE);
    f.set_layer(2);

    // Автоподгонка: text_size = 0 и text_fit. Верхняя граница — theme.font_size.
    f.set_text_size(0.0);
    if one_line {
        f.set_text_one_line(true);
    } else {
        f.set_text_fit(ITEM_PAD);
    }

    let act = Rc::clone(&action);
    let label_for_click = label.clone();
    f.set_on_click(move |_f, x, y, b| {
        eprintln!(
            "[item-click] #{} '{}' at=({},{}) button={}",
            index, label_for_click, x, y, b
        );
        *act.borrow_mut() = Some(index);
    });
    f
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    // ---- Главное окно ----
    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100,
        100,
        800,
        600,
    )?;
    main.set_title("NSTK - Popup Long Text Fit")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.on_draw = Some(Rc::new(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    ));
    main.set_text("ПКМ — открыть попап (узкие кнопки, длинный текст)");
    main.set_text_anchor(TextAnchor::Center { padding: 4 });
    main.set_text_size(14.0);
    main.set_text_color(Color::WHITE);

    main.show()?;
    main.invalidate(Invalidate::Recursive);

    // ---- Попап ----
    let mut popup: Option<Field> = None;
    let popup_action: Rc<RefCell<Option<usize>>> = Rc::new(RefCell::new(None));

    // Три слова, которые НЕ влезают в 140px при 14px.
    // Первая кнопка — многострочная подгонка, вторая — одна строка.
    let items: [(&str, bool); 4] = [
        ("Открыть новый документ", false),
        ("Сохранить все изменения", false),
        ("Экспортировать в файл", true),
        ("Выйти из программы", true),
    ];
    let popup_h = POPUP_PAD * 2 + items.len() as i32 * ITEM_H;

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        // Верхняя граница подгонки.
        font_size: 14.0,
    };

    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);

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
            match ev {
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == main_id {
                        main.invalidate(Invalidate::Recursive);
                    }
                    if let Some(p) = &mut popup {
                        if Some(e.window) == p.window_id() {
                            p.invalidate(Invalidate::Recursive);
                        }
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
                x11rb::protocol::Event::LeaveNotify(e) => {
                    if let Some(p) = &mut popup {
                        if Some(e.event) == p.window_id() {
                            if p.handle_hover(-1, -1) {
                                p.invalidate(Invalidate::SelfOnly);
                            }
                        }
                    }
                    if Some(e.event) == main_id {
                        if main.handle_hover(-1, -1) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::ButtonPress(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    last_mouse = (ax, ay);

                    let is_main = Some(e.event) == main_id;
                    let popup_id = popup.as_ref().and_then(|p| p.window_id());
                    let is_popup = popup_id == Some(e.event);

                    if is_main && e.detail == 3 {
                        if let Some(old) = popup.take() {
                            let _ = old.hide();
                        }

                        let mut p = Field::window_with_type(
                            Rc::clone(&x11),
                            WindowType::PopupMenu,
                            false,
                            ax,
                            ay,
                            POPUP_W as u16,
                            popup_h as u16,
                        )?;
                        p.set_title("menu")?;
                        p.set_clamp_to_screen(true);
                        p.set_bounds(Some(screen_rect));
                        p.on_draw = Some(Rc::new(
                            |buf: &mut PixelBuffer,
                             area: Rect,
                             _theme: &Theme,
                             alpha: f32| {
                                buf.fill_rounded_rect(
                                    area,
                                    (6, 6, 6, 6),
                                    apply_alpha(Color::rgb(0x22, 0x22, 0x30), alpha),
                                );
                                buf.draw_rounded_border(
                                    area,
                                    (6, 6, 6, 6),
                                    1,
                                    apply_alpha(Color::rgb(0x60, 0x60, 0x80), alpha),
                                );
                            },
                        ));

                        for (i, (label, one_line)) in items.iter().enumerate() {
                            p.add_child(menu_item(
                                (*label).to_string(),
                                i,
                                Rc::clone(&popup_action),
                                *one_line,
                            ));
                        }

                        let max_x = (screen_rect.w - POPUP_W).max(0);
                        let max_y = (screen_rect.h - popup_h).max(0);
                        let cx = ax.clamp(screen_rect.x, screen_rect.x + max_x);
                        let cy = ay.clamp(screen_rect.y, screen_rect.y + max_y);

                        p.set_position(cx, cy);
                        p.apply_geometry()?;

                        p.show()?;
                        p.invalidate(Invalidate::Recursive);
                        p.layout(Rect::new(0, 0, p.w, p.h));

                        popup = Some(p);
                    } else if is_popup {
                        if e.detail == 1 {
                            if let Some(p) = &mut popup {
                                let (lx, ly) = (ax - p.x, ay - p.y);
                                let _is_drag = p.handle_press(lx, ly, e.detail);
                                if p.handle_click(lx, ly, e.detail) {
                                    p.invalidate(Invalidate::SelfOnly);
                                }
                            }
                        }
                    } else if is_main {
                        if let Some(p) = popup.take() {
                            let _ = p.hide();
                        } else {
                            let (lx, ly) = (ax - main.x, ay - main.y);
                            let _is_drag = main.handle_press(lx, ly, e.detail);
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

                    if let Some(p) = &mut popup {
                        if Some(e.event) == p.window_id() {
                            let (lx, ly) = (ax - p.x, ay - p.y);
                            if p.handle_hover(lx, ly) {
                                p.invalidate(Invalidate::SelfOnly);
                            }
                        }
                    }
                    if main.handle_motion(dx, dy, ax, ay) {
                        main.invalidate(Invalidate::SelfOnly);
                    } else if Some(e.event) == main_id {
                        let (lx, ly) = (ax - main.x, ay - main.y);
                        if main.handle_hover(lx, ly) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    if let Some(p) = &mut popup {
                        p.handle_release(e.detail, ax, ay, Some(&theme));
                    }
                    main.handle_release(e.detail, ax, ay, Some(&theme));
                }
                _ => {}
            }
        }

        if let Some(idx) = popup_action.borrow_mut().take() {
            let (msg, color) = match idx {
                0 => ("Выбрано: Открыть новый документ".to_string(), Color::rgb(0x80, 0xC0, 0xFF)),
                1 => ("Выбрано: Сохранить все изменения".to_string(), Color::rgb(0x80, 0xFF, 0x80)),
                2 => ("Выбрано: Экспортировать в файл".to_string(), Color::rgb(0xFF, 0xE0, 0x60)),
                3 => ("Выбрано: Выйти из программы".to_string(), Color::rgb(0xFF, 0x80, 0x80)),
                _ => (format!("Выбрано: пункт #{}", idx), Color::WHITE),
            };
            eprintln!("[menu] selected idx={} msg='{}'", idx, msg);

            main.set_text(&msg);
            main.set_text_color(color);
            // Чтобы длинный текст в главном окне тоже подогнался:
            main.set_text_size(0.0);
            main.set_text_fit(4);
            main.invalidate(Invalidate::Recursive);

            if let Some(p) = popup.take() {
                let _ = p.hide();
            }
        }

        if main.is_dirty() {
            main.render(&theme);
            main.clear_dirty();
        }
        if let Some(p) = &mut popup {
            if p.is_dirty() {
                p.render(&theme);
                p.clear_dirty();
            }
        }
    }
}