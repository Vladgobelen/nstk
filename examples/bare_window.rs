//! Голое окно: только X11Backend + Field::window_with_type + show.
//! Ни шрифта, ни виджетов, ни попапа. Замер RSS после каждого шага.

use std::os::fd::BorrowedFd;
use std::rc::Rc;

use nstk::field::{Field, Invalidate, Theme};
use nstk::color::Color;
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

use std::sync::Arc;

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
    eprintln!("[mem] {tag}: {} KB", rss_kb());
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    log("start");

    let x11 = Rc::new(X11Backend::new()?);
    log("after X11Backend::new");

    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);
    let _screen_rect = Rect::new(0, 0, sw, sh);

    let mut win = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100, 100, 400, 300,
    )?;
    log("after window_with_type");

    win.set_title("bare")?;
    win.set_bg(Some(Color::rgb(0x20, 0x20, 0x20)));
    win.show()?;
    win.invalidate(Invalidate::Recursive);
    win.layout(Rect::new(0, 0, win.w, win.h));
    log("after show+layout");

    // Пустой шрифт нельзя — Theme требует Arc<Font>. Загрузим, чтобы
    // рендер не падал, но текст не рисуем.
    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    log("after Font::load");
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let fd = x11.as_raw_fd();
    let mut last_report = std::time::Instant::now();

    loop {
        if last_report.elapsed().as_secs() >= 2 {
            log("periodic");
            last_report = std::time::Instant::now();
        }

        let mut fds = [nix::poll::PollFd::new(
            unsafe { BorrowedFd::borrow_raw(fd) },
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
                    if Some(e.window) == win.window_id() {
                        win.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::ConfigureNotify(e) => {
                    if Some(e.window) == win.window_id() {
                        win.sync_geometry(
                            e.x as i32, e.y as i32,
                            e.width as i32, e.height as i32,
                        );
                        win.layout(Rect::new(0, 0, win.w, win.h));
                    }
                }
                _ => {}
            }
        }

        if win.is_dirty() {
            win.render(&theme);
            win.clear_dirty();
        }
    }
}