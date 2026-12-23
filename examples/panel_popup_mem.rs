//! Замер памяти: панель Dock + попап-окно (PopupMenu).
//!
//! - Панель Dock 1920×32 внизу, strut, без виджетов.
//! - ЛКМ по панели — открыть попап в точке курсора.
//! - ЛКМ вне попапа — закрыть.
//! - В консоль печатается RSS (VmRSS) после каждого шага и каждые 2с.
//!
//! Запуск: cargo run --release --example panel_popup_mem

use std::os::fd::BorrowedFd;
use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::popup_menu::{PopupMenu, PopupMenuItem};
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

const THICKNESS: i32 = 32;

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

fn log_rss(tag: &str) {
    eprintln!("[mem] {tag}: {} KB", rss_kb());
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    log_rss("start");

    let x11 = Rc::new(X11Backend::new()?);
    log_rss("after X11Backend::new");

    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);
    let screen_rect = Rect::new(0, 0, sw, sh);

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    log_rss("after Font::load");

    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let mut panel = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Dock,
        false,
        0, sh - THICKNESS, sw as u16, THICKNESS as u16,
    )?;
    log_rss("after panel window_with_type");

    panel.set_title("mem-panel")?;
    panel.set_clamp_to_screen(true);
    panel.set_bounds(Some(screen_rect));
    panel.set_strut(3, THICKNESS as u32, sw as u32)?;
    panel.lock_drag();
    panel.on_draw = Some(Rc::new(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x2A, 0x3A, 0x5A), alpha));
    }));

    panel.show()?;
    panel.invalidate(Invalidate::Recursive);
    panel.layout(Rect::new(0, 0, panel.w, panel.h));
    log_rss("after panel show+layout");

    let mut menu: Option<PopupMenu> = None;

    let fd = x11.as_raw_fd();
    let mut last_report = std::time::Instant::now();

    loop {
        if last_report.elapsed().as_secs() >= 2 {
            log_rss("periodic");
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
            if let Some(m) = menu.as_mut() {
                if m.handle_event(&ev, &theme) {
                    if !m.is_open() {
                        menu = None;
                        log_rss("after menu closed");
                    }
                    continue;
                }
            }

            match ev {
                x11rb::protocol::Event::ButtonPress(e) => {
                    if Some(e.event) == panel.window_id() && e.detail == 1 {
                        let (rx, ry) = (e.root_x as i32, e.root_y as i32);

                        let items = vec![
                            PopupMenuItem::new("Пункт 1", || println!("1")),
                            PopupMenuItem::new("Пункт 2", || println!("2")),
                            PopupMenuItem::new("Пункт 3", || println!("3")),
                            PopupMenuItem::new("Пункт 4", || println!("4")),
                        ];
                        let mut m = PopupMenu::new(items);
                        if m.open(Rc::clone(&x11), rx, ry, screen_rect).is_ok() {
                            menu = Some(m);
                            log_rss("after menu opened");
                        }
                    }
                }
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == panel.window_id() {
                        panel.invalidate(Invalidate::Recursive);
                    }
                }
                _ => {}
            }
        }

        if panel.is_dirty() {
            panel.render(&theme);
            panel.clear_dirty();
        }
    }
}