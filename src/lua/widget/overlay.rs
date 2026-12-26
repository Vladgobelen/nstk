//! Управление собственными `PopupMenu`, `PopupWindow` и `Tooltip` внутри `LuaWidget`.

use std::rc::Rc;

use mlua::{Function, Table};
use x11rb::protocol::Event;

use crate::field::{Field, Invalidate, Theme};
use crate::geometry::{edge_corner_radii, Rect};
use crate::popup_window::PopupPlacement;
use crate::tooltip::Tooltip;

use super::super::field_diff::sync_popup_from_table;
use super::super::popup::{open_lua_popup, LuaPopup};
use super::{ActiveOverlay, LuaWidget};

impl LuaWidget {
    pub fn has_open_overlay(&self) -> bool {
        self.overlay.is_some()
    }

    pub fn close_overlay(&mut self) {
        if let Some(ov) = self.overlay.take() {
            match ov {
                ActiveOverlay::Menu(mut m) => m.close(),
                ActiveOverlay::Window(mut w, spec) => {
                    w.close();
                    if let Some((tk, sk)) = spec {
                        let _ = self.lua.remove_registry_value(tk);
                        let _ = self.lua.remove_registry_value(sk);
                    }
                }
            }
            if let Ok(on_closed) = self.api.get::<Function>("on_overlay_closed") {
                let _ = on_closed.call::<()>(&self.state);
            }
            let _ = self.lua.gc_step();
        }
    }

    pub fn hide_tooltip(&mut self) {
        self.tooltip_target = None;
        if let Some(tt) = self.tooltip.as_mut() {
            tt.hide();
        }
    }

    pub fn open_table_overlay(&mut self, t: &Table, root_x: i32, root_y: i32, theme: &Theme) -> bool {
        let win_default = edge_corner_radii(&self.position_str, 6);
        let item_default = edge_corner_radii(&self.position_str, 4);

        let lua_ref = Rc::clone(&self.lua);
        let opened = match open_lua_popup(
            Rc::clone(&self.x11),
            t,
            root_x,
            root_y,
            self.popup_style,
            win_default,
            item_default,
            Some(&self.state),
            move |action| {
                if let Some(rest) = action.strip_prefix("custom:") {
                    if let Some((wid, msg)) = rest.split_once(':') {
                        if let Ok(panel_tbl) = lua_ref.globals().get::<Table>("panel") {
                            if let Ok(dispatch_fn) = panel_tbl.get::<Function>("dispatch") {
                                let _ = dispatch_fn.call::<()>((panel_tbl, wid, msg));
                            }
                        }
                    }
                }
            },
        ) {
            Ok(res) => res,
            Err(e) => {
                eprintln!("[nstk][lua:{}] popup error: {e}", self.id);
                return false;
            }
        };

        match opened {
            LuaPopup::None => false,
            LuaPopup::Close => {
                self.close_overlay();
                true
            }
            LuaPopup::Menu(menu) => {
                self.hide_tooltip();
                self.close_overlay();
                self.overlay = Some(ActiveOverlay::Menu(menu));
                true
            }
            LuaPopup::Window(mut win) => {
                self.hide_tooltip();
                self.close_overlay();
                if let Some(wid) = win.window_id() {
                    let _ = self.x11.grab_pointer(wid);
                }
                win.render_if_dirty(theme);
                let spec = match (
                    self.lua.create_registry_value(t.clone()),
                    self.lua.create_registry_value(self.state.clone()),
                ) {
                    (Ok(tk), Ok(sk)) => Some((tk, sk)),
                    _ => None,
                };
                self.overlay = Some(ActiveOverlay::Window(win, spec));
                true
            }
        }
    }

    pub fn handle_overlay_x11_event(&mut self, ev: &Event, theme: &Theme) -> bool {
        if self.overlay.is_none() {
            return false;
        }

        let mut handled = false;
        let mut closed = false;

        match self.overlay.as_mut() {
            Some(ActiveOverlay::Menu(menu)) => {
                if menu.handle_event(ev, theme) {
                    handled = true;
                    closed = !menu.is_open();
                } else if let Event::ButtonPress(_) = ev {
                    self.close_overlay();
                    return false;
                }
            }
            Some(ActiveOverlay::Window(win, _)) => {
                if win.handle_event(ev, theme) {
                    handled = true;
                    closed = !win.is_open();
                } else if let Event::ButtonPress(_) = ev {
                    self.close_overlay();
                    return false;
                }
            }
            None => {}
        }

        if self.hotkeys_dirty.replace(false) {
            self.rebind_hotkeys();
        }

        if closed {
            self.close_overlay();
        }

        handled
    }

    pub fn render_overlay_if_dirty(&mut self, theme: &Theme) {
        if let Some(ActiveOverlay::Window(win, _)) = self.overlay.as_mut() {
            win.render_if_dirty(theme);
        }
    }

    pub fn refresh_overlay_after_hotkey(&mut self, theme: &Theme) {
        if let Some(ActiveOverlay::Window(win, Some((tbl_key, state_key)))) = self.overlay.as_mut() {
            if let (Ok(tbl), Ok(st)) = (
                self.lua.registry_value::<Table>(tbl_key),
                self.lua.registry_value::<Table>(state_key),
            ) {
                if let Ok(on_sync) = tbl.get::<Function>("on_sync") {
                    let _ = on_sync.call::<()>(&st);
                }
                sync_popup_from_table(&tbl, &mut win.field, Some(&st));
                win.field.invalidate(Invalidate::Recursive);
                win.render_if_dirty(theme);
            }
        }
    }

    pub fn update_tooltip(
        &mut self,
        field: &Field,
        host_area: Rect,
        local_x: i32,
        local_y: i32,
        theme: &Theme,
    ) {
        if self.disabled || !self.tooltip_enabled || self.overlay.is_some() {
            self.hide_tooltip();
            return;
        }

        let mut anchor = Rect::new(
            host_area.x + field.x,
            host_area.y + field.y,
            field.w,
            field.h,
        );
        for child in field.children.iter().rev() {
            if child.visible && child.rect().contains(local_x, local_y) {
                anchor = Rect::new(
                    host_area.x + field.x + child.x,
                    host_area.y + field.y + child.y,
                    child.w,
                    child.h,
                );
                break;
            }
        }

        if self.tooltip_target == Some(anchor) {
            return;
        }
        self.tooltip_target = Some(anchor);

        let Ok(tt_fn) = self.api.get::<Function>("tooltip") else {
            self.hide_tooltip();
            return;
        };
        let lines: Vec<String> = match tt_fn.call::<mlua::Value>((&self.state, local_x, local_y)) {
            Ok(mlua::Value::Table(t)) => t
                .sequence_values::<String>()
                .flatten()
                .filter(|s| !s.is_empty())
                .collect(),
            Ok(mlua::Value::String(s)) => {
                let txt = s.to_string_lossy().to_string();
                if txt.is_empty() {
                    Vec::new()
                } else {
                    vec![txt]
                }
            }
            _ => Vec::new(),
        };

        if lines.is_empty() {
            if let Some(tt) = self.tooltip.as_mut() {
                tt.hide();
            }
            return;
        }

        let placement = match self.position_str.as_str() {
            "bottom" => PopupPlacement::Top,
            "left" => PopupPlacement::Right,
            "right" => PopupPlacement::Left,
            _ => PopupPlacement::Bottom,
        };

        if self.tooltip.is_none() {
            let Ok(tt) = Tooltip::new(Rc::clone(&self.x11), self.tooltip_style) else {
                return;
            };
            self.tooltip = Some(tt);
        }

        if let Some(tt) = self.tooltip.as_mut() {
            tt.set_style(self.tooltip_style);
            let _ = tt.show_near(anchor, placement, 4, lines.join("\n"), theme);
        }
    }

    pub fn handle_tooltip_expose(&mut self, win: u32, theme: &Theme) -> bool {
        if let Some(tt) = self.tooltip.as_mut() {
            if tt.window_id() == Some(win) {
                tt.field.invalidate(Invalidate::Recursive);
                tt.render_if_dirty(theme);
                return true;
            }
        }
        false
    }
}
