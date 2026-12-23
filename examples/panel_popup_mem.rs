//! Минимум: панель (32px внизу) + кнопка + 1 PopupMenu с 4 пунктами.
//! Печатает RSS в /proc/self/status после каждого шага, чтобы видно было
//! сколько памяти уходит на каждый объект.

use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::popup_menu::{MenuActionKind, PopupMenu, PopupMenuItem, PopupStyle};
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;
use nstk::{Button, ButtonStyle};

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
    let screen_rect = Rect::new(0, 0, sw, sh);

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    log("after Font::load");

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
        0,
        sh - 32,
        sw as u16,
        32,
    )?;
    panel.set_title("panel")?;
    panel.set_clamp_to_screen(true);
    panel.set_bounds(Some(screen_rect));
    panel.set_on_draw(|buf, area, _theme, alpha| {
        buf.fill_rect(area, apply_alpha(Color::rgb(0x20, 0x20, 0x28), alpha));
    });
    log("after panel window");

    let style = ButtonStyle {
        bg: Color::rgb(0x38, 0x38, 0x48),
        bg_hover: Color::rgb(0x50, 0x50, 0x68),
        bg_pressed: Color::rgb(0x28, 0x28, 0x38),
        text: Color::WHITE,
        border: Some(Color::rgb(0x70, 0x70, 0x80)),
        border_width: 1,
        border_radius: (4, 4, 4, 4),
        ..Default::default()
    };

    let btn = Button::new(4, 2, 100, 28, "Меню", style);
    let mut btn_field = btn.into_field();
    btn_field.set_text_size(12.0);
    btn_field.set_text_color(Color::WHITE);
    panel.add_child(btn_field);
    log("after button");

    panel.show()?;
    log("after panel.show");

    let fd = x11.as_raw_fd();
    let panel_id = panel.window_id();

    let mut active_menu: Option<PopupMenu> = None;

    panel.layout(Rect::new(0, 0, panel.w, panel.h));
    panel.render(&theme);
    panel.clear_dirty();

    loop {
        while let Some(ev) = x11.poll_event()? {
            if let Some(m) = active_menu.as_mut() {
                if m.handle_event(&ev, &theme) {
                    if !m.is_open() {
                        active_menu = None;
                        log("after menu close");
                    }
                    continue;
                }
            }

            match ev {
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == panel_id {
                        panel.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::ButtonPress(e) => {
                    if Some(e.event) == panel_id {
                        let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                        if lx >= 4 && lx < 104 && ly >= 2 && ly < 30 {
                            if let Some(mut m) = active_menu.take() {
                                m.close();
                                log("after menu toggle close");
                            } else {
                                log("before PopupMenu::new");
                                let items = vec![
                                    PopupMenuItem::new("Пункт 1", MenuActionKind::Run("1".into())),
                                    PopupMenuItem::new("Пункт 2", MenuActionKind::Run("2".into())),
                                    PopupMenuItem::new("Пункт 3", MenuActionKind::Run("3".into())),
                                    PopupMenuItem::new("Пункт 4", MenuActionKind::Run("4".into())),
                                ];
                                let mut menu = PopupMenu::new(items)
                                    .with_style(PopupStyle::default())
                                    .with_executor(|act| {
                                        if let MenuActionKind::Run(cmd) = act {
                                            println!("{cmd}");
                                        }
                                    });

                                // Высота 4 пунктов по 30px + отступы 5*2 = 130px; ставим над панелью
                                let menu_y = sh - 32 - 130 - 4;
                                menu.open(Rc::clone(&x11), 4, menu_y, screen_rect)?;
                                active_menu = Some(menu);
                                log("after PopupMenu::open");
                            }
                        }
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    if Some(e.event) == panel_id {
                        let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                        if panel.handle_hover(lx, ly) {
                            panel.invalidate(Invalidate::Recursive);
                        }
                    }
                }
                _ => {}
            }
        }

        if panel.is_dirty() {
            panel.render(&theme);
            panel.clear_dirty();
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
