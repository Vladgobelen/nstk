//! Демо однострочного поля ввода (`nstk::TextInput`).
//!
//! - Два поля ввода: «Имя» и «Путь к иконке».
//! - Клик переключает фокус клавиатуры и перемещает курсор `|` точно в место клика.
//! - Стрелки `←` / `→`, `Home`, `End`, `Backspace`, `Delete` двигают курсор и редактируют текст.
//! - Enter вызывает `on_submit` и выводит результат в окно.
//!
//! Запуск: cargo run --example text_input_demo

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
use nstk::{Button, ButtonStyle, TextInput, TextInputStyle};

fn strip_caret(s: &str) -> String {
    s.replace('|', "")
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
        120,
        120,
        640,
        360,
    )?;
    main.set_title("NSTK - TextInput Demo")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    );

    let mut header = Field::new(0, 0, 640, 40);
    header.set_bg(Some(Color::rgb(0x2A, 0x3A, 0x5A)));
    header.set_text("TEXT INPUT DEMO — кликай в текст, двигай стрелками ←/→, жми Enter");
    header.set_text_anchor(TextAnchor::Center { padding: 4 });
    header.set_text_size(13.0);
    header.set_text_color(Color::WHITE);
    main.add_child(header);

    let status_text = Rc::new(RefCell::new(String::from("Статус: ожидание ввода...")));
    let status_dirty = Rc::new(Cell::new(false));

    let input_style = TextInputStyle {
        font: Some(Arc::clone(&font)),
        ..Default::default()
    };

    // ---- Поле 1: в фокусе по умолчанию ----
    let mut lbl1 = Field::new(40, 64, 560, 22);
    lbl1.set_bg(Some(Color::TRANSPARENT));
    lbl1.set_text("Поле 1 (активно сразу):");
    lbl1.set_text_size(12.0);
    lbl1.set_text_color(Color::rgb(0xB0, 0xB8, 0xC8));
    lbl1.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
    main.add_child(lbl1);

    let mut input1 = TextInput::new(
        40,
        90,
        560,
        34,
        "",
        "Введите текст и нажмите Enter...",
        input_style.clone(),
    );

    let st_c1 = Rc::clone(&status_text);
    let sd_c1 = Rc::clone(&status_dirty);
    input1.set_on_change(move |val| {
        *st_c1.borrow_mut() = format!("Поле 1 (change): \"{val}\"");
        sd_c1.set(true);
    });

    let st_s1 = Rc::clone(&status_text);
    let sd_s1 = Rc::clone(&status_dirty);
    input1.set_on_submit(move |val| {
        *st_s1.borrow_mut() = format!("Поле 1 (SUBMIT): \"{val}\"");
        sd_s1.set(true);
        println!("[submit 1] {val}");
    });

    let field1 = input1.into_field();

    // ---- Поле 2: с начальным значением ----
    let mut lbl2 = Field::new(40, 146, 560, 22);
    lbl2.set_bg(Some(Color::TRANSPARENT));
    lbl2.set_text("Поле 2 (кликните по тексту, чтобы поставить туда курсор):");
    lbl2.set_text_size(12.0);
    lbl2.set_text_color(Color::rgb(0xB0, 0xB8, 0xC8));
    lbl2.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
    main.add_child(lbl2);

    let mut input2 = TextInput::new(
        40,
        172,
        560,
        34,
        "/usr/share/icons/hicolor/64x64/apps/dolphin.png",
        "Путь к файлу...",
        input_style,
    );

    let st_c2 = Rc::clone(&status_text);
    let sd_c2 = Rc::clone(&status_dirty);
    input2.set_on_change(move |val| {
        *st_c2.borrow_mut() = format!("Поле 2 (change): \"{val}\"");
        sd_c2.set(true);
    });

    let st_s2 = Rc::clone(&status_text);
    let sd_s2 = Rc::clone(&status_dirty);
    input2.set_on_submit(move |val| {
        *st_s2.borrow_mut() = format!("Поле 2 (SUBMIT): \"{val}\"");
        sd_s2.set(true);
        println!("[submit 2] {val}");
    });

    let mut field2 = input2.into_field();
    field2.set_focused(false);
    field2.set_border(Some(Color::rgb(0x4A, 0x52, 0x6E)));
    field2.set_text("/usr/share/icons/hicolor/64x64/apps/dolphin.png");

    let idx1 = main.add_child(field1);
    let idx2 = main.add_child(field2);

    // ---- Кнопка очистки ----
    let clear_flag = Rc::new(Cell::new(false));
    let cf = Rc::clone(&clear_flag);
    let mut btn_clear = Button::new(40, 224, 160, 32, "Очистить оба поля", ButtonStyle::default());
    btn_clear.set_on_click(move |_f, _x, _y, b| {
        if b == 1 {
            cf.set(true);
        }
    });
    main.add_child(btn_clear.into_field());

    // ---- Метка статуса ----
    let mut status_lbl = Field::new(40, 280, 560, 36);
    status_lbl.set_bg(Some(Color::rgb(0x26, 0x28, 0x36)));
    status_lbl.set_border(Some(Color::rgb(0x45, 0x4A, 0x60)));
    status_lbl.set_border_width(1);
    status_lbl.set_border_radius(4);
    status_lbl.set_text("Статус: ожидание ввода...");
    status_lbl.set_text_size(13.0);
    status_lbl.set_text_color(Color::rgb(0x80, 0xE0, 0xA0));
    status_lbl.set_text_anchor(TextAnchor::TopLeft { padding: 8 });
    let status_idx = main.add_child(status_lbl);

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.render(&theme);
    main.clear_dirty();
    main.show()?;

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
            if let x11rb::protocol::Event::ButtonPress(e) = &ev {
                if Some(e.event) == main_id && e.detail == 1 {
                    let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                    let hit1 = main.child(idx1).map(|c| c.rect().contains(lx, ly)).unwrap_or(false);
                    let hit2 = main.child(idx2).map(|c| c.rect().contains(lx, ly)).unwrap_or(false);
                    if hit1 {
                        if let Some(f2) = main.child_mut(idx2) {
                            f2.set_focused(false);
                            f2.set_border(Some(Color::rgb(0x4A, 0x52, 0x6E)));
                            if let Some(t) = f2.text().map(strip_caret) {
                                f2.set_text(t);
                            }
                        }
                    } else if hit2 {
                        if let Some(f1) = main.child_mut(idx1) {
                            f1.set_focused(false);
                            f1.set_border(Some(Color::rgb(0x4A, 0x52, 0x6E)));
                            if let Some(t) = f1.text().map(strip_caret) {
                                f1.set_text(t);
                            }
                        }
                    }
                }
            }

            main.handle_event(&ev, &theme);
        }

        if clear_flag.replace(false) {
            if let Some(f1) = main.child_mut(idx1) {
                f1.set_text_color(Color::rgb(0x88, 0x90, 0xA4));
                f1.set_text(if f1.focused {
                    "|Введите текст и нажмите Enter..."
                } else {
                    "Введите текст и нажмите Enter..."
                });
            }
            if let Some(f2) = main.child_mut(idx2) {
                f2.set_text_color(Color::rgb(0x88, 0x90, 0xA4));
                f2.set_text(if f2.focused {
                    "|Путь к файлу..."
                } else {
                    "Путь к файлу..."
                });
            }
            *status_text.borrow_mut() = "Статус: поля очищены".to_string();
            status_dirty.set(true);
        }

        if status_dirty.replace(false) {
            if let Some(lbl) = main.child_mut(status_idx) {
                lbl.set_text(status_text.borrow().clone());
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
