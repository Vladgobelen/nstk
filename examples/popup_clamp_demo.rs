//! Окно-вызыватель 30x30: таскается ЛКМ, меню — по ПКМ.

use std::os::fd::BorrowedFd;
use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::popup_menu::{MenuActionKind, PopupMenu, PopupMenuItem};
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

const TRIGGER: i32 = 30;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);
    let screen_rect = Rect::new(0, 0, sw, sh);

    let mut trigger = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        false,
        200, 200, TRIGGER as u16, TRIGGER as u16,
    )?;
    trigger.set_title("Trigger 30x30")?;
    trigger.set_clamp_to_screen(true);
    trigger.set_bounds(Some(screen_rect));
    trigger.set_bg(Some(Color::rgb(0x80, 0x40, 0x40)));
    trigger.set_text("M");
    trigger.set_text_anchor(TextAnchor::Center { padding: 0 });
    trigger.set_text_size(14.0);
    trigger.set_text_color(Color::WHITE);
    trigger.set_draggable(true);
    trigger.set_drag_button(1);
    trigger.unlock_drag();

    trigger.show()?;
    trigger.invalidate(Invalidate::Recursive);

    let mut menu: Option<PopupMenu> = None;

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    trigger.layout(Rect::new(0, 0, trigger.w, trigger.h));

    let fd = x11.as_raw_fd();
    let mut last_mouse = (0i32, 0i32);
    let mut dragging = false;

    loop {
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
                    }
                    continue;
                }
            }

            match ev {
                x11rb::protocol::Event::ButtonPress(e) => {
                    if Some(e.event) == trigger.window_id() {
                        let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                        last_mouse = (rx, ry);

                        if e.detail == 3 {
                            if menu.is_some() {
                                if let Some(mut m) = menu.take() {
                                    m.close();
                                }
                            } else {
                                let items = vec![
                                    PopupMenuItem::new("Пункт 1", MenuActionKind::Run("[demo] item 1".into())),
                                    PopupMenuItem::new("Пункт 2", MenuActionKind::Run("[demo] item 2".into())),
                                    PopupMenuItem::new("Пункт 3", MenuActionKind::Run("[demo] item 3".into())),
                                ];
                                let mut m = PopupMenu::new(items).with_executor(|act| {
                                    if let MenuActionKind::Run(msg) = act {
                                        println!("{msg}");
                                    }
                                });
                                if let Err(e) = m.open(Rc::clone(&x11), rx, ry, screen_rect) {
                                    eprintln!("[demo] menu open error: {e}");
                                } else {
                                    menu = Some(m);
                                }
                            }
                        } else if e.detail == 1 {
                            let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                            if trigger.handle_press(lx, ly, e.detail) {
                                dragging = true;
                                let _ = x11.grab_pointer(trigger.window_id().unwrap());
                            }
                        }
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                    let dx = rx - last_mouse.0;
                    let dy = ry - last_mouse.1;
                    last_mouse = (rx, ry);
                    if dragging && trigger.handle_motion(dx, dy, rx, ry) {
                        trigger.invalidate(Invalidate::SelfOnly);
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                    if dragging {
                        trigger.handle_release(e.detail, rx, ry, Some(&theme));
                        let _ = x11.ungrab_pointer();
                        dragging = false;
                        trigger.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == trigger.window_id() {
                        trigger.invalidate(Invalidate::Recursive);
                    }
                }
                _ => {}
            }
        }

        if trigger.is_dirty() {
            trigger.layout(Rect::new(0, 0, trigger.w, trigger.h));
            trigger.render(&theme);
            trigger.clear_dirty();
        }
    }
}
