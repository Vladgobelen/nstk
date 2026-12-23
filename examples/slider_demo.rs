//! Демо бегунков (Slider).
//!
//! - Горизонтальный: громкость 0..100, шаг 1.
//! - Вертикальный: яркость 0..100, шаг 5.
//!
//! Результат выводится прямо в окне:
//! - крупный текст «Volume / Brightness» обновляется на on_change;
//! - строка «applied: ...» — по on_release (когда отпустили ползунок).
//!
//! Запуск: cargo run --example slider_demo

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::slider::{Orientation, Slider, SliderStyle};
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    // ---- Главное окно ----
    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100, 100, 720, 460,
    )?;
    main.set_title("NSTK - Slider Demo")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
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
    }));

    // ---- Заголовок ----
    let mut title = Field::new(0, 0, 720, 40);
    title.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x2A, 0x3A, 0x5A), alpha));
    }));
    title.set_text("SLIDER DEMO — тяни ползунки, значения видны ниже");
    title.set_text_anchor(TextAnchor::Center { padding: 4 });
    title.set_text_size(14.0);
    title.set_text_color(Color::WHITE);
    main.add_child(title);

    // ---- Метки-значения (обновляются из колбэков) ----
    // Храним индексы в дереве, чтобы потом менять текст через child_mut.
    let mut vol_value_label = Field::new(40, 70, 320, 50);
    vol_value_label.set_text("Volume: 50");
    vol_value_label.set_text_size(28.0);
    vol_value_label.set_text_color(Color::rgb(0x80, 0xC0, 0xFF));
    vol_value_label.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
    main.add_child(vol_value_label);

    let mut bright_value_label = Field::new(420, 70, 260, 50);
    bright_value_label.set_text("Brightness: 50");
    bright_value_label.set_text_size(28.0);
    bright_value_label.set_text_color(Color::rgb(0xE0, 0xC0, 0x40));
    bright_value_label.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
    main.add_child(bright_value_label);

    // ---- Горизонтальный слайдер: Volume 0..100, шаг 1 ----
    let mut volume = Slider::new(
        40, 150, 320, 40,
        0.0, 100.0, 50.0,
        1.0,
        Orientation::Horizontal,
        SliderStyle {
            fill: Color::rgb(0x40, 0x80, 0xC0),
            ..Default::default()
        },
    );

    // Индекс метки volume в дереве (посчитаем после add_child).
    // on_change обновляет текст метки; т.к. main.add_child уже позади,
    // индекс стабилен.
    // Порядок добавления: title=0, vol_label=1, bright_label=2, ...
    let vol_label_idx = 1usize;

    // on_change: пишем в метку.
    // Колбэк получает только f64, поэтому ловим main через Rc<RefCell<Option<Field>>>?
    // Проще: держим Rc<Cell<f64>> и в loop'е проверяем — но это костыль.
    // Лучше: on_change обновляет текст через слайб-хэндл, который мы
    // сохраним в Rc<RefCell<Option<Slider>>>. Но Slider уже в дереве...
    //
    // Самый простой рабочий путь: держим Rc<Cell<f64>> и в главном цикле
    // каждый кадр сверяем и обновляем метки. Тогда on_change не нужен.
    //
    // Ниже — именно так: слайдеры кладём в main как Field, а их
    // актуальное value читаем в цикле через `main.child_mut(i)`? Нет —
    // там Field, не Slider. Поэтому value храним в Rc<Cell> отдельно.

    let vol_value = Rc::new(std::cell::Cell::new(50.0f64));
    let bright_value = Rc::new(std::cell::Cell::new(50.0f64));

    // on_change пишет в общий Rc<Cell> + помечает main dirty.
    // main у нас переместится в цикл, поэтому dirty пометим через
    // отдельный флаг, который проверим в цикле.
    let vol_dirty = Rc::new(std::cell::Cell::new(false));
    let bright_dirty = Rc::new(std::cell::Cell::new(false));

    let vv = Rc::clone(&vol_value);
    let vd = Rc::clone(&vol_dirty);
    volume.set_on_change(move |v| {
        vv.set(v);
        vd.set(true);
        eprintln!("[volume] {v:.0}");
    });

    let bv = Rc::clone(&bright_value);
    let bd = Rc::clone(&bright_dirty);
    let mut brightness = Slider::new(
        40, 220, 40, 200,
        0.0, 100.0, 50.0,
        5.0,
        Orientation::Vertical,
        SliderStyle {
            fill: Color::rgb(0xE0, 0xC0, 0x40),
            ..Default::default()
        },
    );
    brightness.set_on_change(move |v| {
        bv.set(v);
        bd.set(true);
        eprintln!("[brightness] {v:.0}");
    });

    // «applied» — по on_release.
    let vol_applied = Rc::new(RefCell::new(String::from("volume applied: 50")));
    let va = Rc::clone(&vol_applied);
    let va_dirty = Rc::new(std::cell::Cell::new(true));
    let va_d = Rc::clone(&va_dirty);
    volume.set_on_release(move |v| {
        *va.borrow_mut() = format!("volume applied: {v:.0}");
        va_d.set(true);
        eprintln!("[volume applied] {v:.0}");
    });

    let bright_applied = Rc::new(RefCell::new(String::from("brightness applied: 50")));
    let ba = Rc::clone(&bright_applied);
    let ba_dirty = Rc::new(std::cell::Cell::new(true));
    let ba_d = Rc::clone(&ba_dirty);
    brightness.set_on_release(move |v| {
        *ba.borrow_mut() = format!("brightness applied: {v:.0}");
        ba_d.set(true);
        eprintln!("[brightness applied] {v:.0}");
    });

    // Забираем поля слайдеров и кладём в дерево.
    let volume_field = volume.into_field();
    let brightness_field = brightness.into_field();
    main.add_child(volume_field);
    main.add_child(brightness_field);

    // ---- Строки «applied» ----
    let mut vol_applied_label = Field::new(40, 400, 320, 28);
    vol_applied_label.set_text("volume applied: 50");
    vol_applied_label.set_text_size(14.0);
    vol_applied_label.set_text_color(Color::rgb(0x80, 0x80, 0x90));
    vol_applied_label.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
    let vol_applied_idx = main.add_child(vol_applied_label);

    let mut bright_applied_label = Field::new(420, 400, 260, 28);
    bright_applied_label.set_text("brightness applied: 50");
    bright_applied_label.set_text_size(14.0);
    bright_applied_label.set_text_color(Color::rgb(0x80, 0x80, 0x90));
    bright_applied_label.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
    let bright_applied_idx = main.add_child(bright_applied_label);

    // ---- Подсказка ----
    let mut hint = Field::new(40, 430, 640, 24);
    hint.set_text("ЛКМ по дорожке — прыжок, тяни ползунок — изменение, отпусти — applied");
    hint.set_text_size(12.0);
    hint.set_text_color(Color::rgb(0x80, 0x80, 0x90));
    hint.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
    main.add_child(hint);

    main.show()?;
    main.invalidate(Invalidate::Recursive);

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
                x11rb::protocol::Event::ButtonPress(e) => {
                    let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                    last_mouse = (ax, ay);
                    if Some(e.event) == main_id {
                        let (lx, ly) = (ax - main.x, ay - main.y);
                        let is_drag = main.handle_press(lx, ly, e.detail);
                        if !is_drag && main.handle_click(lx, ly, e.detail) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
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
                        let (lx, ly) = (ax - main.x, ay - main.y);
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

        // ---- Синхронизация меток с on_change/on_release ----
        if vol_dirty.get() {
            vol_dirty.set(false);
            if let Some(lbl) = main.child_mut(vol_label_idx) {
                lbl.set_text(format!("Volume: {:.0}", vol_value.get()));
            }
            main.invalidate(Invalidate::SelfOnly);
        }
        if bright_dirty.get() {
            bright_dirty.set(false);
            if let Some(lbl) = main.child_mut(2) {
                lbl.set_text(format!("Brightness: {:.0}", bright_value.get()));
            }
            main.invalidate(Invalidate::SelfOnly);
        }
        if va_dirty.get() {
            va_dirty.set(false);
            if let Some(lbl) = main.child_mut(vol_applied_idx) {
                lbl.set_text(vol_applied.borrow().clone());
            }
            main.invalidate(Invalidate::SelfOnly);
        }
        if ba_dirty.get() {
            ba_dirty.set(false);
            if let Some(lbl) = main.child_mut(bright_applied_idx) {
                lbl.set_text(bright_applied.borrow().clone());
            }
            main.invalidate(Invalidate::SelfOnly);
        }

        if main.is_dirty() {
            main.render(&theme);
            main.clear_dirty();
        }
    }
}
