//! Демо UTF-8: латиница, кириллица, стрелки, эмодзи, fallback-шрифты.
//!
//! Запуск:
//!   NSTK_DEBUG_TEXT=1 cargo run --example utf8_demo

use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

/// Загрузить шрифт с fallback-цепочкой.
fn load_font() -> Result<Arc<Font>, Box<dyn std::error::Error>> {
    Font::load_with_fallbacks(
        "/usr/share/fonts/corefonts/verdana.ttf",
        &[
            // Noto Sans Symbols 2 — монохромные эмодзи (🔊, 🔒, 🎧, 🔋).
            "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf",
            // DejaVu Sans — стрелки, математика, кириллица.
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
        ],
    )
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
        100, 80, 820, 720,
    )?;
    main.set_title("NSTK - UTF-8 Demo")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        // Сетка для наглядности.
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
    let mut title = Field::new(0, 0, 820, 44);
    title.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x2A, 0x3A, 0x5A), alpha));
    }));
    title.set_text("UTF-8 DEMO — латиница / кириллица / стрелки / эмодзи / fallback");
    title.set_text_anchor(TextAnchor::Center { padding: 4 });
    title.set_text_size(15.0);
    title.set_text_color(Color::WHITE);
    main.add_child(title);

    // ---- Секции (заголовок + текст) ----
    let sections: &[(&str, &str, f32, Color)] = &[
        (
            "1. Латиница (Verdana, основной шрифт)",
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ\nabcdefghijklmnopqrstuvwxyz\n0123456789 !?.,:;",
            16.0,
            Color::rgb(0x80, 0xC0, 0xFF),
        ),
        (
            "2. Кириллица (Verdana, основной шрифт)",
            "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ\nабвгдеёжзийклмнопрстуфхцчшщъыьэюя\nПривет, мир! Ёлка, ёж, съешь ещё.",
            16.0,
            Color::rgb(0x80, 0xFF, 0x80),
        ),
        (
            "3. Стрелки / математика (Verdana или DejaVu)",
            "→ ← ↑ ↓ ↔ ⇒ ⇐ × ÷ ± ≤ ≥ ≠ ∞ √ ∑ ∫ ♪ ♫ ● ○ ■ □ ▲ ▼ ★ ☆",
            18.0,
            Color::rgb(0xFF, 0xE0, 0x60),
        ),
        (
            "4. Эмодзи (Noto Sans Symbols 2 / DejaVu)",
            "🔊 🔉 🔈 🔇 🔒 🔓 🎧 🔋 ♪ ♫ 🎵 ★ ☆ ⚙ ⚡ ✓ ✗",
            20.0,
            Color::rgb(0xFF, 0x80, 0xC0),
        ),
        (
            "5. Символы, которых нет нигде → .notdef (квадратик)",
            "🀄 🀅 🀆 🀇 🀈 🀉 🀊 🀋 🀌",
            20.0,
            Color::rgb(0xC0, 0xC0, 0xC0),
        ),
        (
            "6. Многострочность (\\n как жёсткий перенос)",
            "Строка 1 — латиница: hello\nСтрока 2 — кириллица: привет\nСтрока 3 — эмодзи: 🔊 🔒\nСтрока 4 — конец.",
            14.0,
            Color::rgb(0xE0, 0xE0, 0xF0),
        ),
    ];

    let mut y = 50;
    for (header, body, size, color) in sections {
        // Заголовок секции.
        let mut h = Field::new(10, y, 800, 22);
        h.set_text(*header);
        h.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
        h.set_text_size(12.0);
        h.set_text_color(Color::rgb(0xA0, 0xA0, 0xB0));
        main.add_child(h);
        y += 22;

        // Тело секции: считаем высоту по числу строк.
        let n_lines = body.split('\n').count() as i32;
        let line_h = (size * 1.4).ceil() as i32;
        let body_h = n_lines * line_h + 8;

        let mut b = Field::new(10, y, 800, body_h);
        b.set_text(*body);
        b.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
        b.set_text_size(*size);
        b.set_text_color(*color);
        main.add_child(b);
        y += body_h + 10;
    }

    // ---- Узкая кнопка с длинным кириллическим текстом (text_fit) ----
    let mut fit_btn = Field::new(10, y, 200, 50);
    fit_btn.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
        buf.fill_rounded_rect(area, (6, 6, 6, 6), apply_alpha(Color::rgb(0x50, 0x30, 0x60), alpha));
        buf.draw_rounded_border(area, (6, 6, 6, 6), 1, apply_alpha(Color::rgb(0x80, 0x60, 0xA0), alpha));
    }));
    fit_btn.set_text("Открыть новый документ (text_fit)");
    fit_btn.set_text_anchor(TextAnchor::Center { padding: 6 });
    fit_btn.set_text_size(0.0);
    fit_btn.set_text_fit(6);
    fit_btn.set_text_color(Color::WHITE);
    main.add_child(fit_btn);

    // ---- Узкая кнопка с эмодзи (text_fit, one_line) ----
    let mut emoji_btn = Field::new(220, y, 200, 50);
    emoji_btn.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
        buf.fill_rounded_rect(area, (6, 6, 6, 6), apply_alpha(Color::rgb(0x30, 0x50, 0x30), alpha));
        buf.draw_rounded_border(area, (6, 6, 6, 6), 1, apply_alpha(Color::rgb(0x60, 0xA0, 0x60), alpha));
    }));
    emoji_btn.set_text("🔊 Звук вкл. 🎧");
    emoji_btn.set_text_anchor(TextAnchor::Center { padding: 6 });
    emoji_btn.set_text_size(0.0);
    emoji_btn.set_text_one_line(true);
    emoji_btn.set_text_color(Color::WHITE);
    main.add_child(emoji_btn);

    // ---- Узкая кнопка с кириллицей фиксированного размера (перенос) ----
    let mut wrap_btn = Field::new(430, y, 200, 50);
    wrap_btn.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
        buf.fill_rounded_rect(area, (6, 6, 6, 6), apply_alpha(Color::rgb(0x50, 0x30, 0x30), alpha));
        buf.draw_rounded_border(area, (6, 6, 6, 6), 1, apply_alpha(Color::rgb(0xA0, 0x60, 0x60), alpha));
    }));
    wrap_btn.set_text("Сохранить все изменения (перенос по словам)");
    wrap_btn.set_text_anchor(TextAnchor::Center { padding: 4 });
    wrap_btn.set_text_size(12.0);
    wrap_btn.set_text_color(Color::WHITE);
    main.add_child(wrap_btn);

    // ---- Подсказка ----
    let mut hint = Field::new(10, y + 60, 800, 24);
    hint.set_text("NSTK_DEBUG_TEXT=1 — в stderr посимвольный лог: found=true/false, metrics, gx/gy.");
    hint.set_text_anchor(TextAnchor::TopLeft { padding: 0 });
    hint.set_text_size(11.0);
    hint.set_text_color(Color::rgb(0x80, 0x80, 0x90));
    main.add_child(hint);

    main.show()?;
    main.invalidate(Invalidate::Recursive);

    // ---- Шрифт с fallback-цепочкой ----
    let font = load_font()?;

    // ---- Диагностика в stderr ----
    eprintln!("=== UTF-8 glyph coverage ===");
    let probe: &[(char, &str)] = &[
        ('A', "latin"),
        ('П', "cyrillic"),
        ('ё', "cyrillic"),
        ('→', "arrow"),
        ('×', "math"),
        ('♪', "note"),
        ('●', "circle"),
        ('🔊', "emoji speaker"),
        ('🔒', "emoji lock"),
        ('🔓', "emoji unlock"),
        ('🎧', "emoji headphones"),
        ('🔋', "emoji battery"),
        ('🀄', "mahjong (likely missing)"),
    ];
    for (ch, name) in probe {
        let found = font.has_glyph(*ch);
        eprintln!(
            "  U+{:04X} {:?} {:<28} found={}",
            *ch as u32, ch, name, found
        );
    }
    eprintln!("=== end coverage ===");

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

        if main.is_dirty() {
            main.render(&theme);
            main.clear_dirty();
        }
    }
}