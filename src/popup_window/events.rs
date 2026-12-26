//! Обработка X11-событий и захвата комбинаций клавиш для `PopupWindow`.

use x11rb::protocol::Event;

use crate::field::{Invalidate, Theme};
use crate::x11::keyboard::{decode_key_event, format_key_combo, KeyEvent};

use super::PopupWindow;

impl PopupWindow {
    pub fn handle_event(&mut self, ev: &Event, theme: &Theme) -> bool {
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
                if let Some(wid) = pid {
                    let _ = self.x11.grab_keyboard(wid);
                }
                let lx = ax - self.field.x;
                let ly = ay - self.field.y;
                self.field.clear_focus_recursive();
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
                self.field.invalidate(Invalidate::Recursive);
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
                    self.field.invalidate(Invalidate::Recursive);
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
                self.field.invalidate(Invalidate::Recursive);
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
                        self.field.invalidate(Invalidate::Recursive);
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
