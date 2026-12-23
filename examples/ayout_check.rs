//! Проверка: воспроизводит ровно то, что делает `wow` (SetSize → SetPoint →
//! apply_geometry), и показывает, правильная ли картинка.
//!
//! Запуск: cargo run --example layout_check
//!
//! Что смотреть:
//! - Синее окно 800×600 в ЦЕНТРЕ экрана (а не в -200,-150).
//! - Кнопка 200×60 в ЦЕНТРЕ окна (а не 100×100 в 50,-20).
//! - Жёлтая метка "Hello" ПОД верхним краем окна (а не за верхом).
//! - Зелёный квадрат в ПРАВОМ-НИЖНЕМ углу окна (а не за низом).
//! - Клик по кнопке печатает "[CLICK] button at (x,y)".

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);
    let screen_rect = Rect::new(0, 0, sw, sh);

    // ============================================================
    // 1. Root-окно TestFrame (как в wow CreateFrame("Frame", "TestFrame", UIParent))
    // ============================================================
    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::PopupMenu, // как в wow
        false,
        (sw - 800) / 2,
        (sh - 600) / 2,
        800,
        600,
    )?;
    main.set_title("nstk - layout_check")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_bg(Some(Color::rgb(0x28, 0x28, 0x50))); // синий фон TestFrame

    // ---- Воспроизводим wow/SetSize(400, 300) ДО SetPoint ----
    eprintln!("[check] SetSize(400, 300) BEFORE SetPoint");
    main.set_size(400, 300);
    main.apply_geometry()?;

    // ---- Воспроизводим wow/SetPoint("CENTER", UIParent, "CENTER", 0, 0) ----
    eprintln!("[check] SetPoint(CENTER) with apply_geometry");
    main.set_anchor(Anchor::CENTER);
    main.set_offset_px(0, 0);
    main.apply_geometry()?; // ← вот это в wow ломает x/y
    eprintln!(
        "[check] after apply_geometry: x={} y={} w={} h={}",
        main.x, main.y, main.w, main.h
    );

    // ============================================================
    // 2. Кнопка TestButton (как в wow CreateFrame("Button", "TestButton", TestFrame))
    // ============================================================
    let mut btn = Field::new(0, 0, 100, 100); // дефолт 100x100
    btn.set_bg(Some(Color::rgb(0x40, 0x80, 0x40))); // зелёная кнопка
    btn.set_border(Some(Color::rgb(0x80, 0xC0, 0x80)));
    btn.set_border_width(1);
    btn.set_text("Button");
    btn.set_text_anchor(TextAnchor::Center { padding: 4 });
    btn.set_text_size(13.0);
    btn.set_text_color(Color::WHITE);

    // ---- Воспроизводим wow/SetSize(200, 60) ----
    eprintln!("[check] button SetSize(200, 60)");
    btn.set_size(200, 60);

    // ---- Воспроизводим wow/SetPoint("CENTER", TestFrame, "CENTER", 0, 0) ----
    eprintln!("[check] button SetPoint(CENTER) with apply_geometry");
    btn.set_anchor(Anchor::CENTER);
    btn.set_offset_px(0, 0);
    btn.apply_geometry()?;
    eprintln!(
        "[check] button after apply_geometry: x={} y={} w={} h={}",
        btn.x, btn.y, btn.w, btn.h
    );

    let clicked = Rc::new(Cell::new(false));
    let clicked_cb = Rc::clone(&clicked);
    btn.set_on_click(move |f, x, y, b| {
        eprintln!("[CLICK] button at ({},{}) button={}", x, y, b);
        clicked_cb.set(true);
        f.set_text("CLICKED!");
        f.set_bg(Some(Color::rgb(0xC0, 0x40, 0x40)));
        f.invalidate(Invalidate::SelfOnly);
    });

    // Сохраняем индекс кнопки в main.children ДО add_child — для проверки после.
    let btn_idx = main.add_child(btn);
    let _ = btn_idx;

    // ============================================================
    // 3. Жёлтая метка TestLabel (как в wow SetPoint("TOP", TestFrame, "TOP", 0, -10))
    // ============================================================
    let mut label = Field::new(0, 0, 32, 32);
    label.set_text("Hello, wow!");
    label.set_text_anchor(TextAnchor::TopLeft { padding: 2 });
    label.set_text_size(13.0);
    label.set_text_color(Color::rgb(0xFF, 0xE0, 0x40)); // жёлтый

    eprintln!("[check] label SetPoint(TOP, 0, -10) with apply_geometry");
    label.set_anchor(Anchor::TOP_CENTER);
    label.set_offset_px(0, -10);
    label.apply_geometry()?;
    eprintln!(
        "[check] label after apply_geometry: x={} y={} w={} h={}",
        label.x, label.y, label.w, label.h
    );

    main.add_child(label);

    // ============================================================
    // 4. Зелёный квадрат TestTexture (как в wow SetPoint("BOTTOMRIGHT", TestFrame, "BOTTOMRIGHT", -10, 10))
    // ============================================================
    let mut tex = Field::new(0, 0, 32, 32);
    tex.set_bg(Some(Color::rgb(0x80, 0x40, 0xC0))); // фиолетовый квадрат
    tex.set_border(Some(Color::rgb(0xC0, 0x80, 0xFF)));
    tex.set_border_width(1);
    tex.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x80, 0x40, 0xC0), alpha));
    }));

    eprintln!("[check] tex SetPoint(BOTTOMRIGHT, -10, +10) with apply_geometry");
    tex.set_anchor(Anchor::BOTTOM_RIGHT);
    tex.set_offset_px(-10, 10);
    tex.apply_geometry()?;
    eprintln!(
        "[check] tex after apply_geometry: x={} y={} w={} h={}",
        tex.x, tex.y, tex.w, tex.h
    );

    main.add_child(tex);

    // ============================================================
    // 5. Показать окно и запустить цикл
    // ============================================================
    main.show()?;
    main.invalidate(Invalidate::Recursive);

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    // ---- Один явный layout с правильным parent_rect для Root (экран) ----
    main.layout(Rect::new(0, 0, main.w, main.h));
    eprintln!(
        "[check] after main.layout((0,0,{},{})), children:",
        main.w, main.h
    );
    for i in 0..main.child_count() {
        if let Some(c) = main.child(i) {
            eprintln!(
                "  child[{}]: x={} y={} w={} h={} visible={}",
                i, c.x, c.y, c.w, c.h, c.visible
            );
        }
    }

    // ============================================================
    // 6. Цикл событий
    // ============================================================
    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);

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
                        eprintln!(
                            "[check] ButtonPress at root=({},{}), local=({},{})",
                            ax, ay, lx, ly
                        );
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
                    // nstk: handle_release(button, cursor_x, cursor_y, theme)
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