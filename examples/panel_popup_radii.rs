//! Панель (40px) + попап-меню. Скругления уменьшены вдвое для проверки.
//! Сторона у края 0, к центру — большой радиус.

use std::os::fd::BorrowedFd;
use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::popup_menu::{MenuActionKind, PopupMenu, PopupMenuItem, PopupStyle};
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

const THICKNESS: i32 = 40;
const PANEL_BG: Color = Color(0xFF2A3A5A);

// --- УМЕНЬШИЛИ СКРУГЛЕНИЯ ВДВОЕ ---
const PANEL_RADIUS: i32 = 12; // было 24
const MENU_RADIUS: i32 = 16;  // было 32
const ITEM_RADIUS: i32 = 10;  // было 20

#[derive(Clone, Copy, Debug)]
enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

fn nearest_edge(cx: i32, cy: i32, sw: i32, sh: i32) -> Edge {
    let d = [cy, sh - cy, cx, sw - cx];
    let m = d[0].min(d[1]).min(d[2]).min(d[3]);
    if m == d[0] {
        Edge::Top
    } else if m == d[1] {
        Edge::Bottom
    } else if m == d[2] {
        Edge::Left
    } else {
        Edge::Right
    }
}

fn radii_for(edge: Edge, r: i32) -> (i32, i32, i32, i32) {
    match edge {
        Edge::Top => (0, 0, r, r),
        Edge::Bottom => (r, r, 0, 0),
        Edge::Left => (0, r, r, 0),
        Edge::Right => (r, 0, 0, r),
    }
}

fn install_panel_draw(panel: &mut Field, edge: Edge) {
    let radii = radii_for(edge, PANEL_RADIUS);
    panel.set_on_draw(move |buf, area, _theme, alpha| {
        buf.fill_rounded_rect(area, radii, apply_alpha(PANEL_BG, alpha));
    });
}

fn apply_edge(panel: &mut Field, edge: Edge, sw: i32, sh: i32) {
    let (nx, ny, nw, nh) = match edge {
        Edge::Top => (0, 0, sw, THICKNESS),
        Edge::Bottom => (0, sh - THICKNESS, sw, THICKNESS),
        Edge::Left => (0, 0, THICKNESS, sh),
        Edge::Right => (sw - THICKNESS, 0, THICKNESS, sh),
    };

    install_panel_draw(panel, edge);
    panel.set_position(nx, ny);
    panel.set_size(nw, nh);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);
    let screen_rect = Rect::new(0, 0, sw, sh);

    let mut panel = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Dock,
        false,
        0,
        sh - THICKNESS,
        sw as u16,
        THICKNESS as u16,
    )?;
    panel.set_title("Panel")?;
    panel.set_clamp_to_screen(true);
    panel.set_bounds(Some(screen_rect));
    panel.set_strut(3, THICKNESS as u32, sw as u32)?;
    panel.lock_drag();

    let mut current_edge = Edge::Bottom;
    install_panel_draw(&mut panel, current_edge);

    panel.show()?;
    panel.invalidate(Invalidate::Recursive);

    let mut menu: Option<PopupMenu> = None;

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    panel.layout(Rect::new(0, 0, panel.w, panel.h));

    let fd = x11.as_raw_fd();
    let mut choosing = false;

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
                    if Some(e.event) == panel.window_id() {
                        let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                        if e.detail == 3 {
                            let items = vec![
                                PopupMenuItem::new("Пункт 1", MenuActionKind::Run("item 1".into())),
                                PopupMenuItem::new("Пункт 2", MenuActionKind::Run("item 2".into())),
                                PopupMenuItem::new("Пункт 3", MenuActionKind::Run("item 3".into())),
                            ];
                            let style = PopupStyle {
                                window_radius: radii_for(current_edge, MENU_RADIUS),
                                item_radius: radii_for(current_edge, ITEM_RADIUS),
                                ..Default::default()
                            };
                            let mut m = PopupMenu::new(items)
                                .with_style(style)
                                .with_executor(|act| {
                                    if let MenuActionKind::Run(msg) = act {
                                        println!("{msg}");
                                    }
                                });
                            if m.open(Rc::clone(&x11), rx, ry, screen_rect).is_ok() {
                                menu = Some(m);
                            }
                        } else if e.detail == 1 {
                            choosing = true;
                            let _ = panel.clear_strut();
                            let _ = x11.grab_pointer(panel.window_id().unwrap());
                        }
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    if choosing {
                        let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                        let edge = nearest_edge(rx, ry, sw, sh);
                        current_edge = edge;
                        apply_edge(&mut panel, edge, sw, sh);
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    if choosing {
                        choosing = false;
                        let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                        let _ = x11.ungrab_pointer();
                        let edge = nearest_edge(rx, ry, sw, sh);
                        current_edge = edge;
                        apply_edge(&mut panel, edge, sw, sh);
                        match edge {
                            Edge::Top => {
                                let _ = panel.set_strut(2, THICKNESS as u32, panel.w as u32);
                            }
                            Edge::Bottom => {
                                let _ = panel.set_strut(3, THICKNESS as u32, panel.w as u32);
                            }
                            Edge::Left => {
                                let _ = panel.set_strut(0, THICKNESS as u32, panel.h as u32);
                            }
                            Edge::Right => {
                                let _ = panel.set_strut(1, THICKNESS as u32, panel.h as u32);
                            }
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
            panel.layout(Rect::new(0, 0, panel.w, panel.h));
            panel.render(&theme);
            panel.clear_dirty();
        }
    }
}
