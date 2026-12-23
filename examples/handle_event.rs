//! Панель Dock: перенос по курсору к ближайшему краю + кнопка 🔒/🔓.
//!
//! Демо только создаёт панель и кнопку. Вся логика (клик, выбор края,
//! перенос, strut) — в `Field::handle_event`, цикл — в `Field::run`.

use std::rc::Rc;
use std::sync::Arc;

use nstk::color::Color;
use nstk::field::{Field, TextAnchor, Theme};
use nstk::font::Font;
use nstk::geometry::Rect;
use nstk::x11::window::WindowType;
use nstk::x11::X11Backend;

const PANEL_THICKNESS: i32 = 32;
const BTN: i32 = 32;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x11 = Rc::new(X11Backend::new()?);
    let (sw, sh) = x11.screen_size();
    let (sw, sh) = (sw as i32, sh as i32);
    let screen_rect = Rect::new(0, 0, sw, sh);

    // Панель снизу, тип Dock, strut на низ.
    let mut panel = Field::window_with_type(
        Rc::clone(&x11),
        WindowType::Dock,
        false,
        0, sh - PANEL_THICKNESS, sw as u16, PANEL_THICKNESS as u16,
    )?;
    panel.set_title("Panel")?;
    panel.set_clamp_to_screen(true);
    panel.set_bounds(Some(screen_rect));
    panel.set_bg(Some(Color::rgb(0x2A, 0x3A, 0x5A)));

    // Толщина панели (handle_event читает snap_width).
    panel.set_snap_size(PANEL_THICKNESS, 0);

    // Strut до show, снизу.
    panel.set_strut(3, PANEL_THICKNESS as u32, sw as u32)?;

    // Старт — заблокирован.
    panel.lock_drag();

    // Кнопка 🔒/🔓.
    let mut btn_lock = Field::new(0, 0, BTN, BTN);
    btn_lock.set_bg(Some(Color::rgb(0x80, 0x00, 0x00)));
    btn_lock.set_bg_hover(Some(Color::rgb(0xA0, 0x00, 0x00)));
    btn_lock.set_text("🔒");
    btn_lock.set_text_anchor(TextAnchor::Center { padding: 0 });
    btn_lock.set_text_size(16.0);
    btn_lock.set_text_color(Color::WHITE);

    let lock = panel.drag_lock_handle();
    btn_lock.set_on_click(move |f, _x, _y, _b| {
        let new = !lock.get();
        lock.set(new);
        f.set_text(if new { "🔒" } else { "🔓" });
    });
    panel.add_child(btn_lock);

    panel.show()?;

    let font = Font::load("/usr/share/fonts/corefonts/verdana.ttf")?;
    let theme = Theme {
        bg: Color::BLACK,
        fg: Color::WHITE,
        font: Arc::clone(&font),
        font_size: 14.0,
    };

    // Весь цикл (poll + poll_event + handle_event + render) — в run.
    panel.run(x11, &theme)?;

    Ok(())
}