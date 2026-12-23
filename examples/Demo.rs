//! 1000 объектов с разными параметрами — для замера декомпозиции.
//!
//! Создаёт 1000 кнопок, распределённых по 6 «профилям»:
//! - 0: только геометрия (без текста/рамки/колбэков/anchor) — «пустой Child»;
//! - 1: + текст;
//! - 2: + текст + рамка;
//! - 3: + текст + рамка + колбэк (on_click);
//! - 4: + текст + рамка + колбэк + anchor_state;
//! - 5: всё выше + картинка (image).
//!
//! Печатает:
//! - size_of::<Field>(), size_of::<Text>(), size_of::<BorderStyle>(),
//!   size_of::<Callbacks>(), size_of::<Image>(), size_of::<AnchorState>(),
//!   size_of::<WindowState>(), size_of::<Option<Box<...>>>();
//! - approx_heap = size_of::<Field>() × 1001;
//! - RSS после каждого шага и каждые 2 секунды.
//!
//! Запуск: cargo run --release --example demo_1000

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::anchor::Anchor;
use nstk::field::{apply_alpha, Field, Invalidate, Theme};
use nstk::field::parts::{
    AnchorState, BorderStyle, Callbacks, Image, Text, WindowState,
};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;
use nstk::{Button, ButtonStyle};

const N: usize = 1000;

fn rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse().ok())
        })
        .unwrap_or(0)
}

fn log(tag: &str) {
    eprintln!("[mem] {tag}: RSS={} KB", rss_kb());
}

fn count_fields(f: &Field) -> usize {
    1 + f.children().map(count_fields).sum::<usize>()
}

/// Создать кнопку с заданным «профилем» холодных частей.
/// `profile` 0..=5 — см. шапку файла.
fn make_button(i: usize, profile: u8, x: i32, y: i32) -> Field {
    let color = Color::rgb(
        (0x40 + (i % 8) * 0x10) as u8,
        (0x40 + (i % 4) * 0x20) as u8,
        (0x40 + (i % 2) * 0x40) as u8,
    );
    let style = ButtonStyle {
        bg: color,
        bg_hover: color,
        bg_pressed: color,
        text: Color::WHITE,
        border: Some(Color::rgb(0xFF, 0xFF, 0xFF)),
        border_width: 1,
        border_radius: (0, 0, 0, 0),
        ..Default::default()
    };

    let mut btn = Button::new(0, 0, 180, 80, "", style);

    // Профиль 0 — «пустой»: даже текст не задаём (Button::new его ставит,
    // но мы его очистим, чтобы получить Child без Text).
    if profile == 0 {
        btn.field.clear_text();
        btn.field.clear_image();
        btn.field.border = None; // убираем рамку, которую ставит Button::new
    }

    // Профиль 1 — только текст (Button::new уже поставил).
    // Профиль 2 — текст + рамка (Button::new уже поставил).
    // Профиль 3 — + колбэк.
    if profile >= 3 {
        btn.set_on_click(|_f, _x, _y, _b| {
            // Ничего не делаем — важно, что колбэк есть.
        });
    }

    // Профиль 4 — + anchor_state.
    if profile >= 4 {
        btn.field.set_anchor(Anchor::TOP_LEFT);
        btn.field.set_offset_px(x, y);
    } else {
        btn.field.set_position(x, y);
    }

    // Профиль 5 — + картинка (16×16 ARGB, сплошной цвет).
    if profile >= 5 {
        let pixels = vec![color.0; 16 * 16];
        btn.field.set_image(16, 16, pixels);
    }

    btn.into_field()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    log("start");

    // ---- Размеры структур ----
    eprintln!(
        "[size] Field={} align={}",
        std::mem::size_of::<Field>(),
        std::mem::align_of::<Field>()
    );
    eprintln!("[size] Text={}", std::mem::size_of::<Text>());
    eprintln!("[size] BorderStyle={}", std::mem::size_of::<BorderStyle>());
    eprintln!("[size] Callbacks={}", std::mem::size_of::<Callbacks>());
    eprintln!("[size] Image={}", std::mem::size_of::<Image>());
    eprintln!("[size] AnchorState={}", std::mem::size_of::<AnchorState>());
    eprintln!("[size] WindowState={}", std::mem::size_of::<WindowState>());
    eprintln!(
        "[size] Option<Box<Text>>={}",
        std::mem::size_of::<Option<Box<Text>>>()
    );
    eprintln!(
        "[size] Option<Box<BorderStyle>>={}",
        std::mem::size_of::<Option<Box<BorderStyle>>>()
    );
    eprintln!(
        "[size] Option<Box<Callbacks>>={}",
        std::mem::size_of::<Option<Box<Callbacks>>>()
    );
    eprintln!(
        "[size] Option<Box<Image>>={}",
        std::mem::size_of::<Option<Box<Image>>>()
    );
    eprintln!(
        "[size] Option<Box<AnchorState>>={}",
        std::mem::size_of::<Option<Box<AnchorState>>>()
    );
    eprintln!(
        "[size] Option<Box<WindowState>>={}",
        std::mem::size_of::<Option<Box<WindowState>>>()
    );

    let x11 = Rc::new(X11Backend::new()?);
    log("after X11Backend::new");

    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    // ---- Окно ----
    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100, 100, 900, 700,
    )?;
    main.set_title("NSTK - 1000 fields, 6 profiles")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
    });
    log("after window_with_type");

    // ---- 1000 кнопок: 6 профилей ----
    // Раскладываем в сетку 25×40 (25 колонок × 40 строк = 1000).
    let cols = 25;
    let cell_w = 180;
    let cell_h = 80;
    let gap = 4;

    for i in 0..N {
        let profile = (i % 6) as u8;
        let col = (i % cols) as i32;
        let row = (i / cols) as i32;
        let x = col * (cell_w + gap);
        let y = row * (cell_h + gap);
        let b = make_button(i, profile, x, y);
        main.add_child(b);
    }

    let n_fields = count_fields(&main);
    eprintln!(
        "[tree] fields={} approx_heap={} bytes",
        n_fields,
        n_fields * std::mem::size_of::<Field>()
    );
    log("after 1000 children");

    main.show()?;
    main.invalidate(Invalidate::Recursive);

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    log("after Font::load");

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
    log("after first render");

    // ---- Цикл ----
    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);
    let mut last_report = std::time::Instant::now();

    loop {
        if last_report.elapsed().as_secs() >= 2 {
            log("periodic");
            last_report = std::time::Instant::now();
        }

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
                        let is_drag = main.handle_press(lx, ly, e.detail);
                        if !is_drag {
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