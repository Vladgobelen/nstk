//! Демка: изменение размера кнопки за правый нижний угол.
//!
//! - Кнопка в центре окна.
//! - В правом нижнем углу — «ручка» (квадрат 16×16).
//! - ЛКМ по ручке → drag → размер кнопки меняется (w/h).
//! - Отпустили → размер фиксируется.
//! - Минимум 40×20, чтобы не ушла в ноль.
//!
//! В stderr печатается `w×h` при каждом движении.
//!
//! Запуск: cargo run --example resize_demo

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
use nstk::{Button, ButtonStyle};

const MIN_W: i32 = 40;
const MIN_H: i32 = 20;
const HANDLE: i32 = 16;

/// Состояние drag: тянем ли ручку, и с какого размера начали.
struct DragState {
    active: bool,
    start_w: i32,
    start_h: i32,
    start_x: i32,
    start_y: i32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100, 100, 800, 600,
    )?;
    main.set_title("NSTK - Resize by bottom-right corner")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));

    main.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
    });

    // ---- Кнопка ----
    let style = ButtonStyle {
        bg: Color::rgb(0x30, 0x60, 0x80),
        bg_hover: Color::rgb(0x40, 0x80, 0xA0),
        bg_pressed: Color::rgb(0x20, 0x40, 0x60),
        text: Color::WHITE,
        border: Some(Color::rgb(0xFF, 0xFF, 0xFF)),
        border_width: 2,
        border_radius: (8, 8, 8, 8),
        ..Default::default()
    };

    let btn = Button::new(0, 0, 240, 100, "Тяни за угол", style);
    let mut field = btn.into_field();
    field.set_anchor(Anchor::CENTER);
    field.set_offset_px(0, 0);
    // Ручка рисуется в on_draw кнопки, но логика — снаружи.
    main.add_child(field);

    main.show()?;
    main.invalidate(Invalidate::Recursive);

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let local_rect = Rect::new(0, 0, main.w, main.h);
    main.layout(local_rect);
    main.render(&theme);
    main.clear_dirty();

    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);

    // Состояние drag (снаружи, чтобы жило между событиями).
    let drag = Rc::new(std::cell::RefCell::new(DragState {
        active: false,
        start_w: 0,
        start_h: 0,
        start_x: 0,
        start_y: 0,
    }));

    // Хэндл на drag для on_draw (рисует ручку, когда активна).
    let drag_draw = Rc::clone(&drag);

    // ---- on_draw кнопки: рисуем ручку в правом нижнем углу ----
    // Перезаписываем on_draw, который поставил Button::new,
    // но сохраняем фон (рисуем его сами).
    {
        let btn_ref = main.child_mut(0).unwrap();
        btn_ref.set_on_draw(move |buf, area, _theme, alpha| {
            // Фон (как Button::new).
            buf.fill_rounded_rect(
                area,
                (8, 8, 8, 8),
                apply_alpha(Color::rgb(0x30, 0x60, 0x80), alpha),
            );

            // Ручка в правом нижнем углу.
            let hx = area.x + area.w - HANDLE;
            let hy = area.y + area.h - HANDLE;
            let handle_color = if drag_draw.borrow().active {
                Color::rgb(0xFF, 0xFF, 0x00) // жёлтая, пока тянем
            } else {
                Color::rgb(0xC0, 0xC0, 0xC0) // серая
            };
            buf.fill_rect(
                Rect::new(hx, hy, HANDLE, HANDLE),
                apply_alpha(handle_color, alpha),
            );
            // Рамка ручки.
            buf.draw_rounded_border(
                Rect::new(hx, hy, HANDLE, HANDLE),
                (2, 2, 2, 2),
                1,
                apply_alpha(Color::rgb(0x00, 0x00, 0x00), alpha),
            );
            // Диагональные штрихи (как в resize-хэндле).
            for i in 0..4 {
                let off = i * 4;
                buf.fill_rect(
                    Rect::new(hx + off, hy + HANDLE - 2, 2, 2),
                    apply_alpha(Color::rgb(0x60, 0x60, 0x60), alpha),
                );
            }
        });
    }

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
                        main.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::ConfigureNotify(e) => {
                    if Some(e.window) == main_id {
                        let (ex, ey) = (e.x as i32, e.y as i32);
                        let (ew, eh) = (e.width as i32, e.height as i32);
                        main.sync_geometry(ex, ey, ew, eh);
                    }
                }
                x11rb::protocol::Event::ButtonPress(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    last_mouse = (ax, ay);
                    if Some(e.event) == main_id {
                        let (lx, ly) = (ax - main.x, ay - main.y);

                        // Проверяем, попали ли в ручку правого нижнего угла.
                        let hit_handle = if let Some(c) = main.child(0) {
                            let hx = c.x + c.w - HANDLE;
                            let hy = c.y + c.h - HANDLE;
                            lx >= hx && lx < hx + HANDLE
                                && ly >= hy && ly < hy + HANDLE
                        } else {
                            false
                        };

                        if hit_handle {
                            if let Some(c) = main.child(0) {
                                let mut d = drag.borrow_mut();
                                d.active = true;
                                d.start_w = c.w;
                                d.start_h = c.h;
                                d.start_x = ax;
                                d.start_y = ay;
                            }
                            main.invalidate(Invalidate::Recursive);
                            eprintln!(
                                "[resize] start drag: w={} h={} at=({},{})",
                                drag.borrow().start_w,
                                drag.borrow().start_h,
                                ax, ay
                            );
                            continue;
                        }

                        // Иначе — обычный клик/hover.
                        let is_drag = main.handle_press(lx, ly, e.detail);
                        if !is_drag {
                            if main.handle_click(lx, ly, e.detail) {
                                main.invalidate(Invalidate::Recursive);
                            }
                        }
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    let dx = ax - last_mouse.0;
                    let dy = ay - last_mouse.1;
                    last_mouse = (ax, ay);

                    // Если тянем ручку — меняем размер кнопки.
                    if drag.borrow().active {
                        let d = drag.borrow();
                        let new_w = (d.start_w + (ax - d.start_x)).max(MIN_W);
                        let new_h = (d.start_h + (ay - d.start_y)).max(MIN_H);
                        drop(d);

                        if let Some(c) = main.child_mut(0) {
                            c.set_size(new_w, new_h);
                        }
                        main.layout(Rect::new(0, 0, main.w, main.h));
                        main.invalidate(Invalidate::Recursive);
                        eprintln!("[resize] drag: {}x{}", new_w, new_h);
                    } else {
                        if main.handle_motion(dx, dy, ax, ay) {
                            main.invalidate(Invalidate::SelfOnly);
                        } else if Some(e.event) == main_id {
                            let (lx, ly) = (ax - main.x, ay - main.y);
                            if main.handle_hover(lx, ly) {
                                main.invalidate(Invalidate::SelfOnly);
                            }
                        }
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    if drag.borrow().active {
                        let d = drag.borrow();
                        let new_w = (d.start_w + (ax - d.start_x)).max(MIN_W);
                        let new_h = (d.start_h + (ay - d.start_y)).max(MIN_H);
                        drop(d);
                        eprintln!("[resize] end drag: {}x{}", new_w, new_h);

                        if let Some(c) = main.child_mut(0) {
                            c.set_size(new_w, new_h);
                        }
                        drag.borrow_mut().active = false;
                        main.layout(Rect::new(0, 0, main.w, main.h));
                        main.invalidate(Invalidate::Recursive);
                    } else {
                        main.handle_release(e.detail, ax, ay, Some(&theme));
                    }
                }
                _ => {}
            }
        }

        if main.is_dirty() {
            main.layout(Rect::new(0, 0, main.w, main.h));
            main.render(&theme);
            main.clear_dirty();
        }
    }
}