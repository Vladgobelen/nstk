//! Демо привязок: 9 якорей, scale по осям, offset px/frac, вложенность, пропорции, клавиатура.

use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::anchor::{Anchor, HAlign, OffsetX, OffsetY, Scale, VAlign};
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

fn button(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    bg: Color,
    anchor: Anchor,
    scale: Scale,
) -> Field {
    let mut f = Field::new(x, y, w, h);
    let bg_copy = bg;
    f.set_on_draw(move |buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(bg_copy, alpha));
        buf.fill_rect(
            Rect::new(area.x, area.y, area.w, 1),
            apply_alpha(Color::rgb(0xFF, 0xFF, 0xFF), alpha * 0.5),
        );
    });
    f.set_text(label);
    f.set_text_anchor(TextAnchor::Center { padding: 4 });
    f.set_text_size(12.0);
    f.set_text_color(Color::WHITE);
    f.set_anchor(anchor);
    f.set_scale(scale);
    f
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
        650,
    )?;
    main.set_title("NSTK - Anchor Demo")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        let grid = apply_alpha(Color::rgb(0x30, 0x30, 0x3C), alpha);
        let mut x = area.x;
        while x < area.right() {
            buf.fill_rect(Rect::new(x, area.y, 1, area.h), grid);
            x += 50;
        }
        let mut y = area.y;
        while y < area.bottom() {
            buf.fill_rect(Rect::new(area.x, y, area.w, 1), grid);
            y += 50;
        }
    });

    // ---- Header ----
    let mut header = Field::new(0, 0, 900, 40);
    header.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x2A, 0x3A, 0x5A), alpha));
    });
    header.set_text("HEADER — anchor TOP_LEFT, scale.h");
    header.set_text_anchor(TextAnchor::Center { padding: 4 });
    header.set_text_size(13.0);
    header.set_text_color(Color::WHITE);
    header.set_anchor(Anchor::TOP_LEFT);
    header.set_scale(Scale::H);
    main.add_child(header);

    // ---- Footer ----
    let mut footer = Field::new(0, 0, 900, 28);
    footer.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x5A, 0x3A, 0x2A), alpha));
    });
    footer.set_text("FOOTER — anchor BOTTOM_LEFT, scale.h");
    footer.set_text_anchor(TextAnchor::Center { padding: 4 });
    footer.set_text_size(12.0);
    footer.set_text_color(Color::WHITE);
    footer.set_anchor(Anchor::BOTTOM_LEFT);
    footer.set_scale(Scale::H);
    main.add_child(footer);

    // ---- Sidebar ----
    let mut sidebar = Field::new(0, 0, 180, 582);
    sidebar.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x2A, 0x5A, 0x3A), alpha));
    });
    sidebar.set_text("SIDEBAR\nanchor TOP_LEFT\nscale.v");
    sidebar.set_text_anchor(TextAnchor::TopLeft { padding: 8 });
    sidebar.set_text_size(12.0);
    sidebar.set_text_color(Color::WHITE);
    sidebar.set_anchor(Anchor::TOP_LEFT);
    sidebar.set_scale(Scale::V);
    sidebar.set_offset_px(0, 40);
    main.add_child(sidebar);

    // ---- Aspect Box (2:1) ----
    let mut aspect_box = Field::new(0, 0, 200, 100);
    aspect_box.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgba(0x50, 0x80, 0xFF, 160), alpha));
        buf.fill_rect(Rect::new(area.x, area.y, area.w, 2), apply_alpha(Color::WHITE, alpha));
        buf.fill_rect(Rect::new(area.x, area.bottom() - 2, area.w, 2), apply_alpha(Color::WHITE, alpha));
        buf.fill_rect(Rect::new(area.x, area.y, 2, area.h), apply_alpha(Color::WHITE, alpha));
        buf.fill_rect(Rect::new(area.right() - 2, area.y, 2, area.h), apply_alpha(Color::WHITE, alpha));
    });
    aspect_box.set_text("ASPECT 2:1\nTOP_RIGHT");
    aspect_box.set_text_anchor(TextAnchor::Center { padding: 4 });
    aspect_box.set_text_size(12.0);
    aspect_box.set_text_color(Color::WHITE);
    aspect_box.set_anchor(Anchor::TOP_RIGHT);
    aspect_box.set_scale(Scale::ASPECT);
    aspect_box.set_offset_px(-20, 60);
    main.add_child(aspect_box);

    // ---- Aspect Square ----
    let mut square = Field::new(0, 0, 100, 100);
    square.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgba(0xFF, 0x50, 0x80, 160), alpha));
        buf.fill_rect(Rect::new(area.x, area.y, area.w, 2), apply_alpha(Color::WHITE, alpha));
        buf.fill_rect(Rect::new(area.x, area.bottom() - 2, area.w, 2), apply_alpha(Color::WHITE, alpha));
        buf.fill_rect(Rect::new(area.x, area.y, 2, area.h), apply_alpha(Color::WHITE, alpha));
        buf.fill_rect(Rect::new(area.right() - 2, area.y, 2, area.h), apply_alpha(Color::WHITE, alpha));
    });
    square.set_text("SQUARE\nCENTER");
    square.set_text_anchor(TextAnchor::Center { padding: 4 });
    square.set_text_size(12.0);
    square.set_text_color(Color::WHITE);
    square.set_anchor(Anchor::CENTER);
    square.set_scale(Scale::ASPECT);
    main.add_child(square);

    // ---- 9 якорей ----
    let anchors: [(Anchor, &str, Color); 9] = [
        (Anchor::TOP_LEFT, "TL", Color::rgb(0x80, 0x40, 0x40)),
        (Anchor::TOP_CENTER, "TC", Color::rgb(0x80, 0x60, 0x40)),
        (Anchor::TOP_RIGHT, "TR", Color::rgb(0x80, 0x80, 0x40)),
        (Anchor::CENTER_LEFT, "CL", Color::rgb(0x40, 0x80, 0x40)),
        (Anchor::CENTER, "C", Color::rgb(0x40, 0x80, 0x80)),
        (Anchor::CENTER_RIGHT, "CR", Color::rgb(0x40, 0x60, 0x80)),
        (Anchor::BOTTOM_LEFT, "BL", Color::rgb(0x40, 0x40, 0x80)),
        (Anchor::BOTTOM_CENTER, "BC", Color::rgb(0x60, 0x40, 0x80)),
        (Anchor::BOTTOM_RIGHT, "BR", Color::rgb(0x80, 0x40, 0x60)),
    ];

    for (anchor, label, color) in anchors {
        let offset = match (anchor.h, anchor.v) {
            (HAlign::Left, VAlign::Top) => (200, 50),
            (HAlign::Center, VAlign::Top) => (0, 50),
            (HAlign::Right, VAlign::Top) => (-20, 50),
            (HAlign::Left, VAlign::Middle) => (200, 0),
            (HAlign::Center, VAlign::Middle) => (0, 0),
            (HAlign::Right, VAlign::Middle) => (-20, 0),
            (HAlign::Left, VAlign::Bottom) => (200, -40),
            (HAlign::Center, VAlign::Bottom) => (0, -40),
            (HAlign::Right, VAlign::Bottom) => (-20, -40),
        };
        let mut btn = button(0, 0, 56, 28, label, color, anchor, Scale::NONE);
        btn.set_offset_px(offset.0, offset.1);
        main.add_child(btn);
    }

    // ---- Frac offset ----
    let mut frac_btn = button(
        0,
        0,
        100,
        28,
        "FRAC 25%",
        Color::rgb(0xA0, 0x60, 0x20),
        Anchor::TOP_LEFT,
        Scale::NONE,
    );
    frac_btn.set_offset_x(OffsetX::Frac(0.25));
    frac_btn.set_offset_y(OffsetY::Frac(0.25));
    main.add_child(frac_btn);

    // ---- Кнопки + и - ----
    let should_grow = Arc::new(AtomicBool::new(false));
    let should_shrink = Arc::new(AtomicBool::new(false));

    let mut btn_grow = button(
        0,
        0,
        40,
        28,
        "+",
        Color::rgb(0x30, 0x80, 0x30),
        Anchor::BOTTOM_RIGHT,
        Scale::NONE,
    );
    btn_grow.set_offset_px(-60, -40);
    let g = Arc::clone(&should_grow);
    btn_grow.set_on_click(move |_f, _x, _y, _b| {
        g.store(true, Ordering::Relaxed);
    });
    let grow_idx = main.add_child(btn_grow);

    let mut btn_shrink = button(
        0,
        0,
        40,
        28,
        "-",
        Color::rgb(0x80, 0x30, 0x30),
        Anchor::BOTTOM_RIGHT,
        Scale::NONE,
    );
    btn_shrink.set_offset_px(-10, -40);
    let s = Arc::clone(&should_shrink);
    btn_shrink.set_on_click(move |_f, _x, _y, _b| {
        s.store(true, Ordering::Relaxed);
    });
    main.add_child(btn_shrink);

    // ---- Фокус для клавиатуры на кнопку "+" ----
    if let Some(btn) = main.child_mut(grow_idx) {
        btn.set_focused(true);
        btn.set_on_key(|_f, ch, _mods| {
            if ch == ' ' || ch == '\n' {
                eprintln!("[key] Space/Enter on '+' (fallback to on_click)");
                return false;
            }
            false
        });
    }

    main.show()?;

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
    main.clear_dirty();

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
                        if Some(e.event) == main_id {
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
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
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                            if main.handle_hover(lx, ly) {
                                main.invalidate(Invalidate::SelfOnly);
                            }
                        }
                    }
                    x11rb::protocol::Event::ButtonRelease(e) => {
                        let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                        main.handle_release(e.detail, ax, ay, Some(&theme));
                        main.invalidate(Invalidate::SelfOnly);
                    }
                    x11rb::protocol::Event::KeyPress(e) => {
                        let ch = match e.detail {
                            65 => ' ',
                            36 => '\n',
                            9 => '\t',
                            _ => '\0',
                        };
                        if ch != '\0' && main.handle_key(ch, e.state.into()) {
                            main.invalidate(Invalidate::SelfOnly);
                        }
                    }
                    _ => {}
                }
            }

            if should_grow.swap(false, Ordering::Relaxed) {
                let (w, h) = (main.w + 100, main.h + 60);
                main.set_size(w, h);
                main.layout(Rect::new(0, 0, w, h));
                main.invalidate(Invalidate::Recursive);
            }
            if should_shrink.swap(false, Ordering::Relaxed) {
                let (w, h) = ((main.w - 100).max(400), (main.h - 60).max(300));
                main.set_size(w, h);
                main.layout(Rect::new(0, 0, w, h));
                main.invalidate(Invalidate::Recursive);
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
