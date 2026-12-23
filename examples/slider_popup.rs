//! Демо: слайдер внутри попап-окна, созданного через `Field` +
//! `WindowType::PopupMenu` (override_redirect, без WM-декораций).
//!
//! - ПКМ по главному окну — открыть попап в точке курсора.
//! - Внутри: заголовок, крупное значение, горизонтальный слайдер.
//! - Клик вне попапа — закрыть.
//! - `on_release` дублирует значение в главное окно («applied: N»).
//!
//! Запуск: cargo run --example slider_popup

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{apply_alpha, Anchor, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::slider::{Orientation, Slider, SliderStyle};
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

const POPUP_W: i32 = 260;
const POPUP_H: i32 = 130;
const PAD: i32 = 10;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    // ---- Главное окно ----
    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100, 100, 700, 450,
    )?;
    main.set_title("NSTK - Slider in Popup")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        let grid = apply_alpha(Color::rgb(0x2A, 0x2A, 0x38), alpha);
        let mut x = area.x;
        while x < area.right() {
            buf.fill_rect(Rect::new(x, area.y, 1, area.h), grid);
            x += 40;
        }
        let mut y = area.y;
        while y < area.bottom() {
            buf.fill_rect(Rect::new(area.x, y, area.w, 1), grid);
            y += 40;
        }
    });
    main.set_text("ПКМ — открыть попап со слайдером");
    main.set_text_anchor(TextAnchor::Center { padding: 4 });
    main.set_text_size(16.0);
    main.set_text_color(Color::WHITE);

    // Строка «applied» по центру главного окна, ниже подсказки.
    let mut applied_label = Field::new(0, 0, 700, 30);
    applied_label.set_text("applied: 50");
    applied_label.set_text_anchor(TextAnchor::Center { padding: 4 });
    applied_label.set_text_size(15.0);
    applied_label.set_text_color(Color::rgb(0x80, 0xC0, 0xFF));
    applied_label.set_anchor(Anchor::CENTER);
    applied_label.set_offset_px(0, 80);
    let applied_idx = main.add_child(applied_label);

    // Общее состояние: применённое значение + флаг «надо обновить метку».
    let applied_value = Rc::new(Cell::new(50.0f64));
    let applied_dirty = Rc::new(Cell::new(false));

    let mut popup: Option<Field> = None;
    let mut popup_value_label_idx: Option<usize> = None;
    let popup_value: Rc<Cell<f64>> = Rc::new(Cell::new(50.0));
    let popup_value_dirty: Rc<Cell<bool>> = Rc::new(Cell::new(false));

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
    main.render(&theme);
    main.clear_dirty();
    main.show()?;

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
            // ---- 1. Сначала пробуем отдать событие попапу ----
            let popup_id = popup.as_ref().and_then(|p| p.window_id());
            let is_popup_ev = match &ev {
                x11rb::protocol::Event::ButtonPress(e) => Some(e.event) == popup_id,
                x11rb::protocol::Event::MotionNotify(e) => Some(e.event) == popup_id,
                x11rb::protocol::Event::ButtonRelease(e) => Some(e.event) == popup_id,
                x11rb::protocol::Event::Expose(e) => Some(e.window) == popup_id,
                x11rb::protocol::Event::LeaveNotify(e) => Some(e.event) == popup_id,
                _ => false,
            };

            if is_popup_ev {
                let mut close_popup = false;
                if let Some(p) = popup.as_mut() {
                    match ev {
                        x11rb::protocol::Event::ButtonPress(e) => {
                            let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                            last_mouse = (ax, ay);
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                            let is_drag = p.handle_press(lx, ly, e.detail);
                            if !is_drag && p.handle_click(lx, ly, e.detail) {
                                p.invalidate(Invalidate::SelfOnly);
                            }
                            if !p.visible {
                                close_popup = true;
                            }
                        }
                        x11rb::protocol::Event::MotionNotify(e) => {
                            let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                            let dx = ax - last_mouse.0;
                            let dy = ay - last_mouse.1;
                            last_mouse = (ax, ay);
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                            if p.handle_motion(dx, dy, ax, ay) {
                                p.invalidate(Invalidate::SelfOnly);
                            } else if p.handle_hover(lx, ly) {
                                p.invalidate(Invalidate::SelfOnly);
                            }
                        }
                        x11rb::protocol::Event::ButtonRelease(e) => {
                            let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                            p.handle_release(e.detail, ax, ay, Some(&theme));
                            p.invalidate(Invalidate::SelfOnly);
                        }
                        x11rb::protocol::Event::Expose(e) => {
                            if Some(e.window) == popup_id {
                                p.invalidate(Invalidate::Recursive);
                            }
                        }
                        x11rb::protocol::Event::LeaveNotify(_) => {
                            if p.handle_hover(-1, -1) {
                                p.invalidate(Invalidate::SelfOnly);
                            }
                        }
                        _ => {}
                    }
                }
                if close_popup {
                    popup = None;
                    popup_value_label_idx = None;
                }
                continue;
            }

            // ---- 2. События главного окна ----
            match ev {
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == main_id {
                        main.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::ConfigureNotify(e) => {
                    if Some(e.window) == main_id {
                        main.sync_geometry(
                            e.x as i32, e.y as i32,
                            e.width as i32, e.height as i32,
                        );
                        main.layout(Rect::new(0, 0, main.w, main.h));
                    }
                }
                x11rb::protocol::Event::LeaveNotify(e) => {
                    if Some(e.event) == main_id {
                        if main.handle_hover(-1, -1) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::ButtonPress(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    last_mouse = (ax, ay);

                    if Some(e.event) != main_id {
                        continue;
                    }

                    // ПКМ — открыть попап в точке курсора.
                    if e.detail == 3 {
                        if let Some(old) = popup.take() {
                            let _ = old.hide();
                        }

                        let mut p = Field::window_with_type(
                            Rc::clone(&x11),
                            WindowType::PopupMenu,
                            false,
                            ax, ay,
                            POPUP_W as u16,
                            POPUP_H as u16,
                        )?;
                        p.set_title("slider-popup")?;
                        p.set_clamp_to_screen(true);
                        p.set_bounds(Some(screen_rect));
                        p.set_grab_pointer(true);
                        p.set_on_draw(|buf, area, _theme, alpha| {
                            buf.fill_rounded_rect(
                                area,
                                (8, 8, 8, 8),
                                apply_alpha(Color::rgb(0x22, 0x22, 0x30), alpha),
                            );
                            buf.draw_rounded_border(
                                area,
                                (8, 8, 8, 8),
                                1,
                                apply_alpha(Color::rgb(0x60, 0x60, 0x80), alpha),
                            );
                        });

                        // Заголовок.
                        let mut cap = Field::new(PAD, PAD, POPUP_W - 2 * PAD, 22);
                        cap.set_text("Volume");
                        cap.set_text_size(13.0);
                        cap.set_text_color(Color::rgb(0xC0, 0xC0, 0xD0));
                        cap.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
                        p.add_child(cap);

                        // Крупное значение.
                        let mut val = Field::new(PAD, PAD + 22, POPUP_W - 2 * PAD, 32);
                        val.set_text(format!("{:.0}", popup_value.get()));
                        val.set_text_size(24.0);
                        val.set_text_color(Color::rgb(0x80, 0xC0, 0xFF));
                        val.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
                        let val_idx = p.add_child(val);

                        // Слайдер.
                        let slider_y = PAD + 22 + 32 + 8;
                        let mut slider = Slider::new(
                            PAD, slider_y,
                            POPUP_W - 2 * PAD, 40,
                            0.0, 100.0, popup_value.get(),
                            1.0,
                            Orientation::Horizontal,
                            SliderStyle {
                                fill: Color::rgb(0x40, 0x80, 0xC0),
                                ..Default::default()
                            },
                        );

                        // on_change: пишем в общий Rc<Cell> + флаг.
                        let pv = Rc::clone(&popup_value);
                        let pd = Rc::clone(&popup_value_dirty);
                        slider.set_on_change(move |v| {
                            pv.set(v);
                            pd.set(true);
                            eprintln!("[popup] change {v:.0}");
                        });

                        // Вешаем on_release на Field слайдера, чтобы он не потерялся после into_field().
                        let mut slider_field = slider.into_field();
                        let pv_rel = Rc::clone(&popup_value);
                        let av = Rc::clone(&applied_value);
                        let ad = Rc::clone(&applied_dirty);
                        slider_field.set_on_release(move |_f, _x, _y, _b| {
                            let v = pv_rel.get();
                            av.set(v);
                            ad.set(true);
                            eprintln!("[popup] applied {v:.0}");
                        });

                        p.add_child(slider_field);

                        popup_value_label_idx = Some(val_idx);

                        // Позиционирование с клампом к экрану.
                        let max_x = (screen_rect.w - POPUP_W).max(0);
                        let max_y = (screen_rect.h - POPUP_H).max(0);
                        let cx = ax.clamp(screen_rect.x, screen_rect.x + max_x);
                        let cy = ay.clamp(screen_rect.y, screen_rect.y + max_y);
                        p.set_position(cx, cy);
                        p.apply_geometry()?;
                        p.layout(Rect::new(0, 0, p.w, p.h));
                        p.render(&theme);
                        p.clear_dirty();
                        p.show()?;

                        popup = Some(p);
                        continue;
                    }

                    // ЛКМ вне попапа — закрыть попап (если он открыт),
                    // иначе обработать клик главного окна.
                    if popup.is_some() {
                        if let Some(p) = popup.take() {
                            let _ = p.hide();
                        }
                        popup_value_label_idx = None;
                        continue;
                    }

                    let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                    let is_drag = main.handle_press(lx, ly, e.detail);
                    if !is_drag && main.handle_click(lx, ly, e.detail) {
                        main.invalidate(Invalidate::SelfOnly);
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    let dx = ax - last_mouse.0;
                    let dy = ay - last_mouse.1;
                    last_mouse = (ax, ay);

                    if main.handle_motion(dx, dy, ax, ay) {
                        main.invalidate(Invalidate::SelfOnly);
                    } else if Some(e.event) == main_id {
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
                _ => {}
            }
        }

        // ---- Синхронизация меток ----
        if popup_value_dirty.get() {
            popup_value_dirty.set(false);
            if let (Some(p), Some(idx)) = (popup.as_mut(), popup_value_label_idx) {
                if let Some(lbl) = p.child_mut(idx) {
                    lbl.set_text(format!("{:.0}", popup_value.get()));
                }
                p.invalidate(Invalidate::SelfOnly);
            }
        }
        if applied_dirty.get() {
            applied_dirty.set(false);
            if let Some(lbl) = main.child_mut(applied_idx) {
                lbl.set_text(format!("applied: {:.0}", applied_value.get()));
            }
            main.invalidate(Invalidate::SelfOnly);
        }

        // ---- Рендер ----
        if let Some(p) = popup.as_mut() {
            if p.is_dirty() {
                p.render(&theme);
                p.clear_dirty();
            }
        }
        if main.is_dirty() {
            main.render(&theme);
            main.clear_dirty();
        }
    }
}
