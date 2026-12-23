//! Минималистичная панель Dock по схеме nspanel:
//! - Тип окна всегда `WindowType::Dock`.
//! - Кнопка 🔒/🔓 переключает блокировку панели.
//! - Когда разблокирована (🔓): зажать ЛКМ на панели и тянуть к любому краю
//!   экрана (верх/низ/лево/право) — панель перепрыгивает на ближайший край,
//!   при отпускании выставляется strut.

use std::cell::Cell;
use std::os::fd::BorrowedFd;
use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

const PANEL_THICKNESS: i32 = 32;
const BTN: i32 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

fn nearest_edge(x: i32, y: i32, sw: i32, sh: i32) -> Edge {
    let d_top = y;
    let d_bottom = sh - y;
    let d_left = x;
    let d_right = sw - x;
    let min = d_top.min(d_bottom).min(d_left).min(d_right);
    if min == d_top {
        Edge::Top
    } else if min == d_bottom {
        Edge::Bottom
    } else if min == d_left {
        Edge::Left
    } else {
        Edge::Right
    }
}

fn apply_edge(panel: &mut Field, edge: Edge, sw: i32, sh: i32) {
    let (rect, radii) = match edge {
        Edge::Top => (Rect::new(0, 0, sw, PANEL_THICKNESS), (0, 0, 6, 6)),
        Edge::Bottom => (Rect::new(0, sh - PANEL_THICKNESS, sw, PANEL_THICKNESS), (6, 6, 0, 0)),
        Edge::Left => (Rect::new(0, 0, PANEL_THICKNESS, sh), (0, 6, 6, 0)),
        Edge::Right => (Rect::new(sw - PANEL_THICKNESS, 0, PANEL_THICKNESS, sh), (6, 0, 0, 6)),
    };
    panel.set_rect(rect);
    panel.set_border_radius_each(radii.0, radii.1, radii.2, radii.3);
}

fn apply_strut(panel: &mut Field, edge: Edge, sw: i32, sh: i32) -> Result<(), Box<dyn std::error::Error>> {
    match edge {
        Edge::Top => panel.set_strut(2, PANEL_THICKNESS as u32, sw as u32)?,
        Edge::Bottom => panel.set_strut(3, PANEL_THICKNESS as u32, sw as u32)?,
        Edge::Left => panel.set_strut(0, PANEL_THICKNESS as u32, sh as u32)?,
        Edge::Right => panel.set_strut(1, PANEL_THICKNESS as u32, sh as u32)?,
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);

    let mut current_edge = Edge::Bottom;

    let mut panel = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Dock,
        false,
        0,
        sh - PANEL_THICKNESS,
        sw as u16,
        PANEL_THICKNESS as u16,
    )?;
    panel.set_title("Panel")?;
    panel.set_bg(Some(Color::rgb(0x2A, 0x3A, 0x5A)));
    apply_edge(&mut panel, current_edge, sw, sh);
    apply_strut(&mut panel, current_edge, sw, sh)?;

    // Блокировка на старте
    let panel_locked = Rc::new(Cell::new(true));

    // Кнопка 🔒/🔓
    let mut btn_lock = Field::new(0, 0, BTN, BTN);
    btn_lock.set_bg(Some(Color::rgb(0x80, 0x00, 0x00)));
    btn_lock.set_bg_hover(Some(Color::rgb(0xA0, 0x00, 0x00)));
    btn_lock.set_text("🔒");
    btn_lock.set_text_anchor(TextAnchor::Center { padding: 0 });
    btn_lock.set_text_size(16.0);
    btn_lock.set_text_color(Color::WHITE);

    let lock = Rc::clone(&panel_locked);
    btn_lock.set_on_click(move |f, _x, _y, _b| {
        let next = !lock.get();
        lock.set(next);
        f.set_text(if next { "🔒" } else { "🔓" });
        f.invalidate(Invalidate::SelfOnly);
    });
    panel.add_child(btn_lock);

    panel.show()?;

    let font = Font::load_with_fallbacks(
        "/usr/share/fonts/corefonts/verdana.ttf",
        &[
            "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
        ],
    )?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let fd = x11.as_raw_fd();
    let panel_id = panel.window_id();
    let mut dragging_panel = false;

    panel.layout(Rect::new(0, 0, panel.w, panel.h));
    panel.render(&theme);
    panel.clear_dirty();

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
            match ev {
                x11rb::protocol::Event::ButtonPress(e) => {
                    if Some(e.event) == panel_id && e.detail == 1 {
                        let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                        // Если клик по кнопке — отдаём кнопке
                        if panel.handle_click(lx, ly, e.detail) {
                            panel.invalidate(Invalidate::SelfOnly);
                        } else if !panel_locked.get() {
                            // Иначе, если панель разблокирована — начинаем drag панели
                            dragging_panel = true;
                            let _ = panel.clear_strut();
                            if let Some(id) = panel_id {
                                let _ = x11.grab_pointer(id);
                            }
                        }
                    }
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    if dragging_panel {
                        let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                        let edge = nearest_edge(rx, ry, sw, sh);
                        if edge != current_edge {
                            current_edge = edge;
                            apply_edge(&mut panel, edge, sw, sh);
                            panel.layout(Rect::new(0, 0, panel.w, panel.h));
                            panel.render(&theme);
                            panel.clear_dirty();
                        }
                    } else if Some(e.event) == panel_id {
                        let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                        if panel.handle_hover(lx, ly) {
                            panel.invalidate(Invalidate::SelfOnly);
                        }
                    }
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    if dragging_panel && e.detail == 1 {
                        dragging_panel = false;
                        let _ = x11.ungrab_pointer();
                        let (rx, ry) = (e.root_x as i32, e.root_y as i32);
                        let edge = nearest_edge(rx, ry, sw, sh);
                        current_edge = edge;
                        apply_edge(&mut panel, edge, sw, sh);
                        let _ = apply_strut(&mut panel, edge, sw, sh);
                        panel.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == panel_id {
                        panel.invalidate(Invalidate::Recursive);
                    }
                }
                x11rb::protocol::Event::ConfigureNotify(e) => {
                    if Some(e.window) == panel_id && !dragging_panel {
                        panel.sync_geometry(
                            e.x as i32,
                            e.y as i32,
                            e.width as i32,
                            e.height as i32,
                        );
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
