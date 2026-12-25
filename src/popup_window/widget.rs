//! Виджет «Всплывающее окно» (`PopupWindow`) поверх `Field`.

use std::cell::Cell;
use std::rc::Rc;

use crate::color::Color;
use crate::field::{apply_alpha, Field, Invalidate, Theme};
use crate::geometry::Rect;
use crate::x11::keyboard::{decode_key_event, format_key_combo, KeyEvent};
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
    x11: Rc<X11Backend>,
    open: bool,
    grab_keyboard: bool,
    close_on_item_click: bool,
    capture_combo: Rc<Cell<bool>>,
    on_combo_captured: Option<Box<dyn FnMut(&mut Field, Option<String>)>>,
    on_after_input: Option<Box<dyn FnMut(&mut Field)>>,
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
            grab_keyboard: false,
            close_on_item_click: false,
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

    pub fn set_close_on_item_click(&mut self, close: bool) {
        self.close_on_item_click = close;
    }

    pub fn capture_flag(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.capture_combo)
    }

    pub fn is_capturing_combo(&self) -> bool {
        self.capture_combo.get()
    }

    pub fn set_capturing_combo(&self, active: bool) {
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
        if self.grab_keyboard {
            if let Some(wid) = self.field.window_id() {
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
        self.field.grab_pointer = false;
        let _ = self.field.hide();
        let _ = self.x11.ungrab_pointer();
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

    pub fn handle_event(&mut self, ev: &x11rb::protocol::Event, theme: &Theme) -> bool {
        use x11rb::protocol::Event;

        if !self.is_open() {
            return false;
        }

        let pid = self.window_id();

        match ev {
            Event::ButtonPress(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                if !self.contains(ax, ay) {
                    self.close();
                    return false;
                }
                let lx = ax - self.field.x;
                let ly = ay - self.field.y;
                let is_drag = self.field.handle_press(lx, ly, e.detail);
                if !is_drag {
                    let (hit, child_closes) = self.field.handle_click_with_close(lx, ly, e.detail);
                    if hit {
                        if let Some(cb) = self.on_after_input.as_mut() {
                            cb(&mut self.field);
                        }
                        if child_closes || self.close_on_item_click {
                            self.close();
                            return true;
                        }
                    }
                }
                if !self.field.visible {
                    self.close();
                    return true;
                }
                self.render_if_dirty(theme);
                true
            }
            Event::MotionNotify(e) => {
                if Some(e.event) != pid && !self.field.grab_pointer {
                    return false;
                }
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                let lx = ax - self.field.x;
                let ly = ay - self.field.y;
                self.field.handle_motion(0, 0, ax, ay);
                if self.field.handle_hover(lx, ly) {
                    if let Some(cb) = self.on_after_input.as_mut() {
                        cb(&mut self.field);
                    }
                    self.field.invalidate(Invalidate::SelfOnly);
                }
                self.render_if_dirty(theme);
                true
            }
            Event::ButtonRelease(e) => {
                if Some(e.event) != pid && !self.field.grab_pointer {
                    return false;
                }
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                self.field.handle_release(e.detail, ax, ay, Some(theme));
                self.render_if_dirty(theme);
                true
            }
            Event::KeyPress(e) => {
                if self.capture_combo.get() {
                    if e.detail == 9 {
                        self.capture_combo.set(false);
                        if let Some(cb) = self.on_combo_captured.as_mut() {
                            cb(&mut self.field, None);
                        }
                        self.render_if_dirty(theme);
                        return true;
                    }
                    let combo_opt = {
                        let conn = self.x11.conn.borrow();
                        format_key_combo(&conn, e.detail, u16::from(e.state))
                    };
                    if let Some(combo) = combo_opt {
                        self.capture_combo.set(false);
                        if let Some(cb) = self.on_combo_captured.as_mut() {
                            cb(&mut self.field, Some(combo));
                        }
                        self.render_if_dirty(theme);
                    }
                    return true;
                }

                let key = decode_key_event(e);
                if key == KeyEvent::Escape {
                    self.close();
                    return true;
                }
                if key != KeyEvent::Unknown {
                    if self.field.handle_key_event(key, u16::from(e.state)) {
                        self.field.invalidate(Invalidate::SelfOnly);
                    }
                    if key == KeyEvent::Enter {
                        self.close();
                        return true;
                    }
                }
                self.render_if_dirty(theme);
                true
            }
            Event::Expose(e) => {
                if Some(e.window) == pid {
                    self.field.invalidate(Invalidate::Recursive);
                    self.render_if_dirty(theme);
                    true
                } else {
                    false
                }
            }
            Event::LeaveNotify(e) => {
                if Some(e.event) == pid {
                    if self.field.handle_hover(-1, -1) {
                        self.field.invalidate(Invalidate::SelfOnly);
                        self.render_if_dirty(theme);
                    }
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }
}

impl Drop for PopupWindow {
    fn drop(&mut self) {
        self.close();
    }
}
