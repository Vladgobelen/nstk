//! Обработка X11-событий и вложенных подменю для `PopupMenu`.

use std::rc::Rc;

use crate::field::{Invalidate, Theme};
use crate::geometry::Rect;
use crate::x11::keyboard::{decode_key_event, KeyEvent};

use super::PopupMenu;

impl PopupMenu {
    pub(super) fn close_submenu(&mut self) {
        if let Some((_, mut sub)) = self.active_submenu.take() {
            sub.close_without_ungrab();
        }
    }

    pub(super) fn close_without_ungrab(&mut self) {
        self.close_submenu();
        if let Some(mut p) = self.popup_field.take() {
            p.grab_pointer = false;
            if p.visible {
                let _ = p.hide();
            }
        }
    }

    fn open_submenu_for(&mut self, idx: usize, parent_rect: Rect, theme: &Theme) {
        if let Some((cur_idx, _)) = &self.active_submenu {
            if *cur_idx == idx {
                return;
            }
        }
        self.close_submenu();

        let Some(item) = self.items.get(idx) else {
            return;
        };
        let Some(sub_items) = item.submenu.clone() else {
            return;
        };
        let Some(item_rect) = self.item_rects.get(idx).and_then(|r| *r) else {
            return;
        };
        let Some(x11) = self.x11_cache.as_ref().map(Rc::clone) else {
            return;
        };

        let mut sub_menu = PopupMenu::new(sub_items)
            .with_style(self.style)
            .with_item_size(self.item_h, self.pad)
            .with_width(self.width);

        if let Some(exec) = &self.on_execute {
            sub_menu.on_execute = Some(Rc::clone(exec));
        }

        let sub_x_right = parent_rect.x + parent_rect.w - 4;
        let sub_x_left = parent_rect.x - self.width + 4;
        let sub_x = if sub_x_right + self.width <= self.screen_rect_cache.right() {
            sub_x_right
        } else {
            sub_x_left.max(self.screen_rect_cache.x)
        };
        let sub_y = parent_rect.y + item_rect.y;

        if sub_menu
            .open_internal(x11, sub_x, sub_y, self.screen_rect_cache, false)
            .is_ok()
        {
            if let Some(sp) = sub_menu.popup_field.as_mut() {
                sp.render(theme);
                sp.clear_dirty();
            }
            self.active_submenu = Some((idx, Box::new(sub_menu)));
        }
    }

    pub fn handle_event(&mut self, ev: &x11rb::protocol::Event, theme: &Theme) -> bool {
        if let x11rb::protocol::Event::KeyPress(e) = ev {
            if decode_key_event(e) == KeyEvent::Escape {
                self.close();
                return true;
            }
        }

        if let x11rb::protocol::Event::ButtonPress(e) = ev {
            if !self.contains(e.root_x as i32, e.root_y as i32) {
                self.close();
                return false;
            }
        }

        let mut sub_closed_by_action = false;
        if let Some((_, sub)) = self.active_submenu.as_mut() {
            let hit_sub = match ev {
                x11rb::protocol::Event::ButtonPress(e) => {
                    sub.contains(e.root_x as i32, e.root_y as i32)
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    sub.contains(e.root_x as i32, e.root_y as i32)
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    sub.contains(e.root_x as i32, e.root_y as i32)
                }
                x11rb::protocol::Event::Expose(_) => true,
                _ => false,
            };

            if hit_sub {
                sub.handle_event(ev, theme);
                if !sub.is_open() {
                    sub_closed_by_action = true;
                } else {
                    return true;
                }
            }
        }

        if sub_closed_by_action {
            self.close();
            return true;
        }

        let Some(mut p) = self.popup_field.take() else {
            return false;
        };
        let parent_rect = p.rect();

        let mut handled = false;
        let mut hovered_item: Option<usize> = None;

        match ev {
            x11rb::protocol::Event::ButtonPress(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                let (lx, ly) = (ax - p.x, ay - p.y);
                let _ = p.handle_press(lx, ly, e.detail);
                let _ = p.handle_click(lx, ly, e.detail);
                p.invalidate(Invalidate::SelfOnly);
                handled = true;
            }
            x11rb::protocol::Event::MotionNotify(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                let (lx, ly) = (ax - p.x, ay - p.y);
                let _ = p.handle_motion(0, 0, ax, ay);
                if p.handle_hover(lx, ly) {
                    p.invalidate(Invalidate::SelfOnly);
                }
                for (i, r_opt) in self.item_rects.iter().enumerate() {
                    if let Some(r) = r_opt {
                        if ly >= r.y && ly < r.y + r.h && lx >= 0 && lx < parent_rect.w {
                            hovered_item = Some(i);
                            break;
                        }
                    }
                }
                handled = true;
            }
            x11rb::protocol::Event::ButtonRelease(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                p.handle_release(e.detail, ax, ay, Some(theme));
                handled = true;
            }
            x11rb::protocol::Event::Expose(e) => {
                if Some(e.window) == p.window_id() {
                    p.invalidate(Invalidate::Recursive);
                }
                handled = true;
            }
            _ => {}
        }

        if p.visible {
            if p.is_dirty() {
                p.render(theme);
                p.clear_dirty();
            }
            self.popup_field = Some(p);
        } else {
            self.close_submenu();
        }

        if let Some(h_idx) = hovered_item {
            if self.items.get(h_idx).and_then(|it| it.submenu.as_ref()).is_some() {
                self.open_submenu_for(h_idx, parent_rect, theme);
            } else {
                self.close_submenu();
            }
        }

        let selected = self.action_idx.borrow_mut().take();
        if let Some(idx) = selected {
            let has_sub = self.items.get(idx).and_then(|it| it.submenu.as_ref()).is_some();
            if has_sub {
                self.open_submenu_for(idx, parent_rect, theme);
            } else {
                let action = self.items.get(idx).map(|it| it.action.clone());
                self.close();
                if let (Some(act), Some(exec)) = (action, self.on_execute.as_ref()) {
                    (exec.borrow_mut())(&act);
                }
            }
        }

        handled
    }
}
