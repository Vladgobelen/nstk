//! Виджет «Всплывающее окно» (`PopupWindow`) поверх `Field`.

use std::cell::Cell;
use std::rc::Rc;

use x11rb::wrapper::ConnectionExt;

use crate::color::Color;
use crate::field::{apply_alpha, Field, Invalidate, Theme};
use crate::geometry::Rect;
use crate::x11::window::WindowType;
use crate::x11::X11Backend;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupPlacement {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy)]
pub struct PopupWindowStyle {
    pub bg: Color,
    pub border: Color,
    pub border_width: i32,
    pub radius: (i32, i32, i32, i32),
}

impl Default for PopupWindowStyle {
    fn default() -> Self {
        Self {
            bg: Color::rgb(0x22, 0x24, 0x30),
            border: Color::rgb(0x55, 0x5A, 0x72),
            border_width: 1,
            radius: (6, 6, 6, 6),
        }
    }
}

pub struct PopupWindow {
    pub field: Field,
    pub(super) x11: Rc<X11Backend>,
    pub(super) open: bool,
    pub(super) grab_keyboard: bool,
    pub(super) close_on_item_click: bool,
    pub(super) close_on_outside_click: bool,
    pub(super) capture_combo: Rc<Cell<bool>>,
    pub(super) on_combo_captured: Option<Box<dyn FnMut(&mut Field, Option<String>)>>,
    pub(super) on_after_input: Option<Box<dyn FnMut(&mut Field)>>,
}

impl PopupWindow {
    pub fn new(
        x11: Rc<X11Backend>,
        x: i32,
        y: i32,
        w: u16,
        h: u16,
        grab_pointer: bool,
        style: PopupWindowStyle,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (sw, sh) = x11.screen_size();
        let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

        let max_x = (screen_rect.w - w as i32).max(0);
        let max_y = (screen_rect.h - h as i32).max(0);
        let cx = x.clamp(0, max_x);
        let cy = y.clamp(0, max_y);

        let mut field = Field::window_with_type(
            Rc::clone(&x11),
            WindowType::PopupMenu,
            false,
            cx,
            cy,
            w,
            h,
        )?;

        field.set_clamp_to_screen(true);
        field.set_bounds(Some(screen_rect));
        field.set_grab_pointer(grab_pointer);

        Self::apply_style_to_field(&mut field, style);

        Ok(Self {
            field,
            x11,
            open: false,
            grab_keyboard: true,
            close_on_item_click: false,
            close_on_outside_click: true,
            capture_combo: Rc::new(Cell::new(false)),
            on_combo_captured: None,
            on_after_input: None,
        })
    }

    fn apply_style_to_field(field: &mut Field, style: PopupWindowStyle) {
        field.set_on_draw(move |buf, area, _theme, alpha| {
            buf.fill_rounded_rect(area, style.radius, apply_alpha(style.bg, alpha));
            if style.border_width > 0 {
                buf.draw_rounded_border(
                    area,
                    style.radius,
                    style.border_width,
                    apply_alpha(style.border, alpha),
                );
            }
        });
        field.invalidate(Invalidate::Recursive);
    }

    pub fn set_style(&mut self, style: PopupWindowStyle) {
        Self::apply_style_to_field(&mut self.field, style);
    }

    pub fn open_near(
        x11: Rc<X11Backend>,
        anchor: Rect,
        placement: PopupPlacement,
        gap: i32,
        w: u16,
        h: u16,
        grab_pointer: bool,
        style: PopupWindowStyle,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (sw, sh) = x11.screen_size();
        let (sw, sh) = (sw as i32, sh as i32);
        let pw = w as i32;
        let ph = h as i32;

        let (raw_x, raw_y) = match placement {
            PopupPlacement::Top => (anchor.x, anchor.y - ph - gap),
            PopupPlacement::Bottom => (anchor.x, anchor.bottom() + gap),
            PopupPlacement::Left => (anchor.x - pw - gap, anchor.y),
            PopupPlacement::Right => (anchor.right() + gap, anchor.y),
        };

        let cx = raw_x.clamp(0, (sw - pw).max(0));
        let cy = raw_y.clamp(0, (sh - ph).max(0));

        let mut win = Self::new(x11, cx, cy, w, h, grab_pointer, style)?;
        win.open()?;
        Ok(win)
    }

    pub fn set_grab_keyboard(&mut self, grab: bool) {
        self.grab_keyboard = grab;
    }

    pub fn grabs_keyboard(&self) -> bool {
        self.grab_keyboard
    }

    pub fn set_close_on_item_click(&mut self, close: bool) {
        self.close_on_item_click = close;
    }

    pub fn set_close_on_outside_click(&mut self, close: bool) {
        self.close_on_outside_click = close;
    }

    pub fn closes_on_outside_click(&self) -> bool {
        self.close_on_outside_click
    }

    pub fn capture_flag(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.capture_combo)
    }

    pub fn is_capturing_combo(&self) -> bool {
        self.capture_combo.get()
    }

    pub fn set_capturing_combo(&mut self, active: bool) {
        self.capture_combo.set(active);
    }

    pub fn set_on_combo_captured<F>(&mut self, f: F)
    where
        F: FnMut(&mut Field, Option<String>) + 'static,
    {
        self.on_combo_captured = Some(Box::new(f));
    }

    pub fn set_on_after_input<F>(&mut self, f: F)
    where
        F: FnMut(&mut Field) + 'static,
    {
        self.on_after_input = Some(Box::new(f));
    }

    pub fn add_child(&mut self, child: Field) -> usize {
        self.field.add_child(child)
    }

    pub fn open(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.field.apply_geometry()?;
        self.field.layout(Rect::new(0, 0, self.field.w, self.field.h));
        self.field.invalidate(Invalidate::Recursive);
        self.field.show()?;
        if let Some(wid) = self.field.window_id() {
            {
                let conn = self.x11.conn.borrow();
                let _ = conn.sync();
            }
            if self.grab_keyboard {
                let _ = self.x11.grab_keyboard(wid);
            }
        }
        self.open = true;
        Ok(())
    }

    pub fn close(&mut self) {
        if !self.open {
            return;
        }
        self.open = false;
        self.capture_combo.set(false);
        if self.grab_keyboard {
            let _ = self.x11.ungrab_keyboard();
        }
        let had_ptr_grab = self.field.grab_pointer;
        self.field.grab_pointer = false;
        let _ = self.field.hide();
        if had_ptr_grab {
            let _ = self.x11.ungrab_pointer();
        }
    }

    pub fn is_open(&self) -> bool {
        self.open && self.field.visible
    }

    pub fn contains(&self, root_x: i32, root_y: i32) -> bool {
        if !self.is_open() {
            return false;
        }
        self.field.rect().contains(root_x, root_y)
    }

    pub fn window_id(&self) -> Option<u32> {
        self.field.window_id()
    }

    pub fn render_if_dirty(&mut self, theme: &Theme) {
        if self.is_open() && self.field.is_dirty() {
            self.field.render(theme);
            self.field.clear_dirty();
        }
    }
}

impl Drop for PopupWindow {
    fn drop(&mut self) {
        self.close();
    }
}
