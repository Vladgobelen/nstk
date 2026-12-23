//! Демо виджета всплывающих подсказок (`nstk::Tooltip`), привязанных к кнопкам с 4 сторон.
//!
//! Запуск: cargo run --example tooltip_demo

use std::os::fd::BorrowedFd;
use std::rc::Rc;
use std::sync::Arc;

use nstk::buffer::PixelBuffer;
use nstk::color::Color;
use nstk::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;
use nstk::{Button, ButtonStyle, PopupPlacement, Tooltip, TooltipStyle};

fn make_btn(x: i32, y: i32, w: i32, h: i32, label: &str, bg: Color) -> Field {
    let style = ButtonStyle {
        bg,
        bg_hover: Color::rgb(0x4E, 0x62, 0x8A),
        bg_pressed: Color::rgb(0x2A, 0x36, 0x50),
        text: Color::WHITE,
        border: Some(Color::rgb(0x70, 0x80, 0xA0)),
        border_hover: Some(Color::WHITE),
        border_pressed: Some(Color::rgb(0x90, 0xC0, 0xFF)),
        border_width: 1,
        border_radius: (6, 6, 6, 6),
    };
    Button::new(x, y, w, h, label, style).into_field()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    let mut main = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Normal,
        true,
        150,
        150,
        760,
        420,
    )?;
    main.set_title("NSTK - Tooltip Demo (4 sides)")?;
    main.set_clamp_to_screen(true);
    main.set_bounds(Some(screen_rect));
    main.set_on_draw(
        |buf: &mut PixelBuffer, area: Rect, _theme: &Theme, alpha: f32| {
            buf.fill_rect(area, apply_alpha(Color::rgb(0x1E, 0x1E, 0x28), alpha));
        },
    );

    let mut header = Field::new(0, 0, 760, 40);
    header.set_bg(Some(Color::rgb(0x2A, 0x3A, 0x5A)));
    header.set_text("TOOLTIP DEMO — привязка с 4 сторон: Top / Bottom / Left / Right");
    header.set_text_anchor(TextAnchor::Center { padding: 4 });
    header.set_text_size(13.0);
    header.set_text_color(Color::WHITE);
    main.add_child(header);

    let items: [(&str, Color, Rect, PopupPlacement, &str); 4] = [
        (
            "Сверху (Top)",
            Color::rgb(0x34, 0x56, 0x78),
            Rect::new(110, 120, 210, 48),
            PopupPlacement::Top,
            "PopupPlacement::Top\nТултип над кнопкой",
        ),
        (
            "Снизу (Bottom)",
            Color::rgb(0x68, 0x48, 0x34),
            Rect::new(440, 120, 210, 48),
            PopupPlacement::Bottom,
            "PopupPlacement::Bottom\nТултип под кнопкой",
        ),
        (
            "Слева (Left)",
            Color::rgb(0x34, 0x68, 0x56),
            Rect::new(160, 260, 200, 48),
            PopupPlacement::Left,
            "PopupPlacement::Left\nСлева от кнопки",
        ),
        (
            "Справа (Right)",
            Color::rgb(0x56, 0x34, 0x68),
            Rect::new(400, 260, 200, 48),
            PopupPlacement::Right,
            "PopupPlacement::Right\nСправа от кнопки",
        ),
    ];

    for (label, color, rect, _, _) in &items {
        main.add_child(make_btn(rect.x, rect.y, rect.w, rect.h, label, *color));
    }

    let mut tooltip = Tooltip::new(Rc::clone(&x11), TooltipStyle::default())?;

    main.layout(Rect::new(0, 0, main.w, main.h));
    main.render(&theme);
    main.clear_dirty();
    main.show()?;

    let fd = x11.as_raw_fd();
    let main_id = main.window_id();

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
            match &ev {
                x11rb::protocol::Event::MotionNotify(e) => {
                    if Some(e.event) == main_id {
                        let (lx, ly) = (e.event_x as i32, e.event_y as i32);
                        let win_origin_x = e.root_x as i32 - lx;
                        let win_origin_y = e.root_y as i32 - ly;

                        let mut hovered: Option<(Rect, PopupPlacement, &str)> = None;
                        for (_, _, rect, placement, tip) in &items {
                            if rect.contains(lx, ly) {
                                let abs_rect = Rect::new(
                                    win_origin_x + rect.x,
                                    win_origin_y + rect.y,
                                    rect.w,
                                    rect.h,
                                );
                                hovered = Some((abs_rect, *placement, tip));
                                break;
                            }
                        }

                        if let Some((anchor, placement, tip)) = hovered {
                            tooltip.show_near(anchor, placement, 8, tip, &theme)?;
                        } else {
                            tooltip.hide();
                        }
                    }
                }
                x11rb::protocol::Event::LeaveNotify(e) => {
                    if Some(e.event) == main_id {
                        tooltip.hide();
                    }
                }
                x11rb::protocol::Event::ButtonPress(_) => {
                    tooltip.hide();
                }
                x11rb::protocol::Event::Expose(e) => {
                    if Some(e.window) == tooltip.window_id() {
                        tooltip.field.invalidate(Invalidate::Recursive);
                        tooltip.render_if_dirty(&theme);
                    }
                }
                _ => {}
            }

            main.handle_event(&ev, &theme);
        }

        if main.is_dirty() {
            main.layout(Rect::new(0, 0, main.w, main.h));
            main.render(&theme);
            main.clear_dirty();
        }
    }
}
