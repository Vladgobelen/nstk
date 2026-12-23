//! Демо виджета всплывающего окна (`nstk::PopupWindow`).
//!
//! - 4 кнопки открывают `PopupWindow::open_near` сверху, снизу, слева и справа от якоря.
//! - 5-я кнопка открывает интерактивный попап с `TextInput` и кнопкой «Применить».
//! - Закрывается по `Escape` или клику вне попапа без ручной обработки X11 в цикле.
//!
//! Запуск: cargo run --example popup_window_demo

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
use nstk::{
    Button, ButtonStyle, PopupPlacement, PopupWindow, PopupWindowStyle, TextInput, TextInputStyle,
};

fn make_btn(x: i32, y: i32, w: i32, h: i32, label: &str, bg: Color) -> Button {
    let style = ButtonStyle {
        bg,
        bg_hover: Color::rgb(0x4E, 0x62, 0x8A),
        bg_pressed: Color::rgb(0x2A, 0x36, 0x50),
        text: Color::WHITE,
        border: Some(Color::rgb(0x70, 0x80, 0xA0)),
        border_hover: Some(Color::WHITE),
        border_pressed: Some(Color::rgb(0x90, 0xC0, 0xFF)),
        border_width: 1,
        border_radius: (6, 6, 6, 6),
    };
    Button::new(x, y, w, h, label, style)
}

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

    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        150,
        150,
        760,
        460,
    )?;
    main.set_title("NSTK - PopupWindow Demo")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    );

    let mut header = Field::new(0, 0, 760, 40);
    header.set_bg(Some(Color::rgb(0x2A, 0x3A, 0x5A)));
    header.set_text("POPUP WINDOW DEMO — open_near (Top / Bottom / Left / Right) + TextInput");
    header.set_text_anchor(TextAnchor::Center { padding: 4 });
    header.set_text_size(13.0);
    header.set_text_color(Color::WHITE);
    main.add_child(header);

    let result_text = Rc::new(RefCell::new(String::from("Результат: пока ничего не выбрано")));
    let result_dirty = Rc::new(Cell::new(false));

    let mut status_lbl = Field::new(40, 390, 680, 34);
    status_lbl.set_bg(Some(Color::rgb(0x26, 0x28, 0x36)));
    status_lbl.set_border(Some(Color::rgb(0x45, 0x4A, 0x60)));
    status_lbl.set_border_width(1);
    status_lbl.set_border_radius(4);
    status_lbl.set_text("Результат: пока ничего не выбрано");
    status_lbl.set_text_size(13.0);
    status_lbl.set_text_color(Color::rgb(0x80, 0xD0, 0xFF));
    status_lbl.set_text_anchor(TextAnchor::Center { padding: 4 });
    let status_idx = main.add_child(status_lbl);

    let pending_open: Rc<RefCell<Option<(usize, u8)>>> = Rc::new(RefCell::new(None));

    let specs = [
        (300, 120, 160, 44, "Открыть СВЕРХУ", Color::rgb(0x34, 0x56, 0x78), 0u8),
        (300, 260, 160, 44, "Открыть СНИЗУ", Color::rgb(0x34, 0x68, 0x56), 1u8),
        (110, 190, 160, 44, "Открыть СЛЕВА", Color::rgb(0x68, 0x48, 0x34), 2u8),
        (490, 190, 160, 44, "Открыть СПРАВА", Color::rgb(0x56, 0x34, 0x68), 3u8),
        (270, 325, 220, 44, "Попап с TextInput", Color::rgb(0x3A, 0x5A, 0x9A), 4u8),
    ];

    for (x, y, w, h, label, color, mode) in specs {
        let mut btn = make_btn(x, y, w, h, label, color);
        let po = Rc::clone(&pending_open);
        let idx_slot = Rc::new(Cell::new(0usize));
        let idx_read = Rc::clone(&idx_slot);
        btn.set_on_click(move |_f, _lx, _ly, button| {
            if button == 1 {
                *po.borrow_mut() = Some((idx_read.get(), mode));
            }
        });
        let idx = main.add_child(btn.into_field());
        idx_slot.set(idx);
    }

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.render(&theme);
    main.clear_dirty();
    main.show()?;

    let mut popup: Option<PopupWindow> = None;
    let fd = x11.as_raw_fd();
    let main_id = main.window_id();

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
            if let Some(p) = popup.as_mut() {
                if p.handle_event(&ev, &theme) {
                    if !p.is_open() {
                        popup = None;
                    }
                    continue;
                }
                if !p.is_open() {
                    popup = None;
                }
            }

            main.handle_event(&ev, &theme);
            if Some(ev_window(&ev)) == main_id && main.is_dirty() {
                main.render(&theme);
                main.clear_dirty();
            }
        }

        if let Some((btn_idx, mode)) = pending_open.borrow_mut().take() {
            if let Some(mut old) = popup.take() {
                old.close();
            }

            let btn_rect = main
                .child(btn_idx)
                .map(|c| Rect::new(main.x + c.x, main.y + c.y, c.w, c.h))
                .unwrap_or(Rect::new(main.x + 200, main.y + 200, 160, 44));

            if mode < 4 {
                let (placement, title) = match mode {
                    0 => (PopupPlacement::Top, "Попап сверху от кнопки"),
                    1 => (PopupPlacement::Bottom, "Попап снизу от кнопки"),
                    2 => (PopupPlacement::Left, "Попап слева от кнопки"),
                    _ => (PopupPlacement::Right, "Попап справа от кнопки"),
                };

                let mut pw = PopupWindow::open_near(
                    Rc::clone(&x11),
                    btn_rect,
                    placement,
                    6,
                    220,
                    96,
                    true,
                    PopupWindowStyle::default(),
                )?;

                let mut lbl = Field::new(10, 10, 200, 28);
                lbl.set_bg(Some(Color::TRANSPARENT));
                lbl.set_text(title);
                lbl.set_text_size(12.0);
                lbl.set_text_color(Color::WHITE);
                lbl.set_text_anchor(TextAnchor::Center { padding: 2 });
                pw.add_child(lbl);

                let rt = Rc::clone(&result_text);
                let rd = Rc::clone(&result_dirty);
                let mut ok_btn = make_btn(50, 50, 120, 32, "Выбрать", Color::rgb(0x36, 0x6E, 0x4A));
                ok_btn.set_on_click(move |_f, _x, _y, b| {
                    if b == 1 {
                        *rt.borrow_mut() = format!("Результат: {title}");
                        rd.set(true);
                    }
                });
                let mut ok_field = ok_btn.into_field();
                ok_field.set_closes_popup(true);
                pw.add_child(ok_field);

                pw.open()?;
                pw.render_if_dirty(&theme);
                popup = Some(pw);
            } else {
                let mut pw = PopupWindow::open_near(
                    Rc::clone(&x11),
                    btn_rect,
                    PopupPlacement::Top,
                    6,
                    320,
                    126,
                    true,
                    PopupWindowStyle::default(),
                )?;

                let mut cap = Field::new(12, 10, 296, 20);
                cap.set_bg(Some(Color::TRANSPARENT));
                cap.set_text("Введите имя и нажмите Enter или Применить:");
                cap.set_text_size(12.0);
                cap.set_text_color(Color::rgb(0xD8, 0xE0, 0xF0));
                cap.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
                pw.add_child(cap);

                let draft = Rc::new(RefCell::new(String::new()));
                let d_change = Rc::clone(&draft);
                let d_submit = Rc::clone(&draft);
                let rt_sub = Rc::clone(&result_text);
                let rd_sub = Rc::clone(&result_dirty);

                let mut inp = TextInput::new(
                    12,
                    36,
                    296,
                    32,
                    "",
                    "Например: firefox",
                    TextInputStyle {
                        font: Some(Arc::clone(&font)),
                        ..Default::default()
                    },
                );
                inp.set_on_change(move |val| {
                    *d_change.borrow_mut() = val.to_string();
                });
                inp.set_on_submit(move |val| {
                    *d_submit.borrow_mut() = val.to_string();
                    *rt_sub.borrow_mut() = format!("Введено по Enter: \"{val}\"");
                    rd_sub.set(true);
                });
                pw.add_child(inp.into_field());

                let d_btn = Rc::clone(&draft);
                let rt_btn = Rc::clone(&result_text);
                let rd_btn = Rc::clone(&result_dirty);
                let mut apply_btn =
                    make_btn(100, 80, 120, 32, "Применить", Color::rgb(0x36, 0x58, 0x9A));
                apply_btn.set_on_click(move |_f, _x, _y, b| {
                    if b == 1 {
                        let v = d_btn.borrow().clone();
                        *rt_btn.borrow_mut() = format!("Применено кнопкой: \"{v}\"");
                        rd_btn.set(true);
                    }
                });
                let mut apply_field = apply_btn.into_field();
                apply_field.set_closes_popup(true);
                pw.add_child(apply_field);

                pw.open()?;
                pw.render_if_dirty(&theme);
                popup = Some(pw);
            }
        }

        if result_dirty.replace(false) {
            if let Some(lbl) = main.child_mut(status_idx) {
                lbl.set_text(result_text.borrow().clone());
            }
            main.invalidate(Invalidate::SelfOnly);
        }

        if main.is_dirty() {
            main.layout(Rect::new(0, 0, main.w, main.h));
            main.render(&theme);
            main.clear_dirty();
        }
    }
}

fn ev_window(ev: &x11rb::protocol::Event) -> u32 {
    match ev {
        x11rb::protocol::Event::Expose(e) => e.window,
        x11rb::protocol::Event::ButtonPress(e) => e.event,
        x11rb::protocol::Event::ButtonRelease(e) => e.event,
        x11rb::protocol::Event::MotionNotify(e) => e.event,
        _ => 0,
    }
}
