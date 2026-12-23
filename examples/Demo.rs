//! 1000 объектов с разными параметрами — для замера декомпозиции.
//!
//! Запуск: cargo run --release --example Demo

use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::anchor::Anchor;
use nstk::field::parts::{AnchorState, BorderStyle, Callbacks, Image, Text, WindowState};
use nstk::field::{apply_alpha, Field, Invalidate, Theme};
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

fn make_button(i: usize, profile: u8, x: i32, y: i32) -> Field {
    let r = (0x40 + (i % 8) * 0x10) as u8;
    let g = (0x40 + (i % 4) * 0x20) as u8;
    let b = (0x40 + (i % 2) * 0x40) as u8;
    let color = Color::rgb(r, g, b);
    let hover = Color::rgb(r.saturating_add(35), g.saturating_add(35), b.saturating_add(35));
    let pressed = Color::rgb(r.saturating_sub(30), g.saturating_sub(30), b.saturating_sub(30));

    let style = ButtonStyle {
        bg: color,
        bg_hover: hover,
        bg_pressed: pressed,
        text: Color::WHITE,
        border: Some(Color::rgb(0xFF, 0xFF, 0xFF)),
        border_width: 1,
        border_radius: (0, 0, 0, 0),
        ..Default::default()
    };

    let mut btn = Button::new(0, 0, 180, 80, "", style);

    if profile == 0 {
        btn.field.clear_text();
        btn.field.clear_image();
        btn.field.set_border(None);
    }

    if profile >= 3 {
        btn.set_on_click(|_f, _x, _y, _b| {});
    }

    if profile >= 4 {
        btn.field.set_anchor(Anchor::TOP_LEFT);
        btn.field.set_offset_px(x, y);
    } else {
        btn.field.set_position(x, y);
    }

    if profile >= 5 {
        let pixels = vec![color.0; 16 * 16];
        btn.field.set_image(16, 16, pixels);
    }

    btn.into_field()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    log("start");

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

    let x11 = Rc::new(X11Backend::new()?);
    log("after X11Backend::new");

    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100,
        100,
        900,
        700,
    )?;
    main.set_title("NSTK - 1000 fields, 6 profiles")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
    });
    log("after window_with_type");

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

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    log("after Font::load");

    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.clear_dirty();
    log("after layout");

    let fd = x11.as_raw_fd();
    let main_id = main.window_id();
    let mut last_mouse = (0i32, 0i32);
    let mut last_report = std::time::Instant::now();

    loop {
        if last_report.elapsed().as_secs() >= 2 {
            log("periodic");
            last_report = std::time::Instant::now();
        }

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
                        if main.handle_motion(dx, dy, ax, ay) {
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
                        main.handle_release(e.detail, ax, ay, Some(&theme));
                        main.invalidate(Invalidate::Recursive);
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
        match nix::poll::poll(&mut fds, nix::poll::PollTimeout::from(2000u16)) {
            Ok(_) => {}
            Err(nix::errno::Errno::EINTR) => continue,
            Err(e) => return Err(format!("poll failed: {e}").into()),
        }
    }
}
