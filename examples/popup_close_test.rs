//! Проверка: попап закрывается по клику вне меню.

use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::popup_menu::{MenuActionKind, PopupMenu, PopupMenuItem};
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);
    let screen_rect = Rect::new(0, 0, sw, sh);

    let mut panel = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        100, 100, 800, 600,
    )?;
    panel.set_title("Popup Close Test")?;
    panel.set_clamp_to_screen(true);
    panel.set_bounds(Some(screen_rect));
    panel.set_bg(Some(Color::rgb(0x1E, 0x1E, 0x28)));
    panel.set_text("ЛКМ — открыть меню. ЛКМ вне меню — закрыть.");
    panel.set_text_anchor(TextAnchor::Center { padding: 4 });
    panel.set_text_size(14.0);
    panel.set_text_color(Color::WHITE);

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    panel.layout(Rect::new(0, 0, panel.w, panel.h));
    panel.render(&theme);
    panel.clear_dirty();
    panel.show()?;

    let mut menu: Option<PopupMenu> = None;

    let fd = x11.as_raw_fd();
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
            if let Some(m) = menu.as_mut() {
                if m.handle_event(&ev, &theme) {
                    if !m.is_open() {
                        menu = None;
                    }
                    continue;
                }
            }

            if let x11rb::protocol::Event::ButtonPress(e) = ev {
                if Some(e.event) == panel.window_id() {
                    let (rx, ry) = (e.root_x as i32, e.root_y as i32);

                    if let Some(mut m) = menu.take() {
                        m.close();
                    } else {
                        let items = vec![
                            PopupMenuItem::new("Пункт 1", MenuActionKind::Run("item 1".into())),
                            PopupMenuItem::new("Пункт 2", MenuActionKind::Run("item 2".into())),
                            PopupMenuItem::new("Пункт 3", MenuActionKind::Run("item 3".into())),
                        ];
                        let mut m = PopupMenu::new(items).with_executor(|act| {
                            if let MenuActionKind::Run(msg) = act {
                                println!("{msg}");
                            }
                        });
                        if m.open(Rc::clone(&x11), rx, ry, screen_rect).is_ok() {
                            menu = Some(m);
                        }
                    }
                }
            }

            if let x11rb::protocol::Event::Expose(e) = &ev {
                if Some(e.window) == panel.window_id() {
                    panel.invalidate(Invalidate::Recursive);
                }
            }
        }

        if panel.is_dirty() {
            panel.layout(Rect::new(0, 0, panel.w, panel.h));
            panel.render(&theme);
            panel.clear_dirty();
        }
    }
}
