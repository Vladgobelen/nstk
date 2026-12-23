//! Демка: изменение размера кнопки за правый нижний угол (с сохранением штатной анимации кнопки).
//!
//! Запуск: cargo run --example resize_demo

use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::anchor::Anchor;
use nstk::field::{apply_alpha, Field, Invalidate, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;
use nstk::{Button, ButtonStyle};

const MIN_W: i32 = 40;
const MIN_H: i32 = 20;
const HANDLE: i32 = 16;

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
        100,
        100,
        800,
        600,
    )?;
    main.set_title("NSTK - Resize by bottom-right corner")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));

    main.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
    });

    let style = ButtonStyle {
        bg: Color::rgb(0x30, 0x60, 0x80),
        bg_hover: Color::rgb(0x40, 0x80, 0xA0),
        bg_pressed: Color::rgb(0x20, 0x40, 0x60),
        text: Color::WHITE,
        border: Some(Color::rgb(0xFF, 0xFF, 0xFF)),
        border_hover: Some(Color::rgb(0xC0, 0xE0, 0xFF)),
        border_pressed: Some(Color::rgb(0xFF, 0xD0, 0x40)),
        border_width: 2,
        border_radius: (8, 8, 8, 8),
    };

    let drag = Rc::new(std::cell::RefCell::new(DragState {
        active: false,
        start_w: 0,
        start_h: 0,
        start_x: 0,
        start_y: 0,
    }));

    // Ручка ресайза как дочерний Field внутри кнопки (не перекрывает on_draw самой кнопки!)
    let mut handle = Field::new(0, 0, HANDLE, HANDLE);
    handle.set_anchor(Anchor::BOTTOM_RIGHT);
    handle.set_offset_px(0, 0);
    let drag_draw = Rc::clone(&drag);
    handle.set_on_draw(move |buf, area, _theme, alpha| {
        let handle_color = if drag_draw.borrow().active {
            Color::rgb(0xFF, 0xFF, 0x00)
        } else {
            Color::rgb(0xC0, 0xC0, 0xC0)
        };
        buf.fill_rect(area, apply_alpha(handle_color, alpha));
        buf.draw_rounded_border(
            area,
            (2, 2, 2, 2),
            1,
            apply_alpha(Color::rgb(0x00, 0x00, 0x00), alpha),
        );
        for i in 0..4 {
            let off = i * 4;
            buf.fill_rect(
                Rect::new(area.x + off, area.y + HANDLE - 2, 2, 2),
                apply_alpha(Color::rgb(0x60, 0x60, 0x60), alpha),
            );
        }
    });

    let btn = Button::new(0, 0, 240, 100, "Тяни за угол", style);
    let mut field = btn.into_field();
    field.set_anchor(Anchor::CENTER);
    field.set_offset_px(0, 0);
    field.add_child(handle);
    main.add_child(field);

    main.show()?;

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.clear_dirty();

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
                        if Some(e.event) == main_id && e.detail == 1 {
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);

                            let hit_handle = if let Some(c) = main.child(0) {
                                let hx = c.x + c.w - HANDLE;
                                let hy = c.y + c.h - HANDLE;
                                lx >= hx && lx < hx + HANDLE && ly >= hy && ly < hy + HANDLE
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
                                if let Some(id) = main_id {
                                    let _ = x11.grab_pointer(id);
                                }
                                main.invalidate(Invalidate::Recursive);
                                continue;
                            }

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

                        if drag.borrow().active {
                            let d = drag.borrow();
                            let new_w = (d.start_w + (ax - d.start_x) * 2).max(MIN_W);
                            let new_h = (d.start_h + (ay - d.start_y) * 2).max(MIN_H);
                            drop(d);

                            if let Some(c) = main.child_mut(0) {
                                c.set_size(new_w, new_h);
                            }
                            main.layout(Rect::new(0, 0, main.w, main.h));
                            main.invalidate(Invalidate::Recursive);
                        } else if main.handle_motion(dx, dy, ax, ay) {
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
                        if drag.borrow().active && e.detail == 1 {
                            let d = drag.borrow();
                            let new_w = (d.start_w + (ax - d.start_x) * 2).max(MIN_W);
                            let new_h = (d.start_h + (ay - d.start_y) * 2).max(MIN_H);
                            drop(d);
                            let _ = x11.ungrab_pointer();

                            if let Some(c) = main.child_mut(0) {
                                c.set_size(new_w, new_h);
                            }
                            drag.borrow_mut().active = false;
                            main.layout(Rect::new(0, 0, main.w, main.h));
                            main.invalidate(Invalidate::Recursive);
                        } else {
                            main.handle_release(e.detail, ax, ay, Some(&theme));
                            main.invalidate(Invalidate::Recursive);
                        }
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
