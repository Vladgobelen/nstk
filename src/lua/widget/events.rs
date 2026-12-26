//! Диспетчеризация событий мыши, клавиатуры, таймера и IPC-сокета в `LuaWidget`.

use mlua::{Function, Value};
use x11rb::protocol::Event;

use crate::field::{Field, Invalidate, Theme};

use super::{ActiveOverlay, LuaWidget};

impl LuaWidget {
    fn sync_screen_coords(&self, field: &Field, root_x: i32, root_y: i32, lx: i32, ly: i32) {
        let (sw, sh) = self.x11.screen_size();
        let _ = self.state.set("screen_x", root_x - lx);
        let _ = self.state.set("screen_y", root_y - ly);
        let _ = self.state.set("screen_w", field.w);
        let _ = self.state.set("screen_h", field.h);
        let _ = self.state.set("screen_total_w", sw as i32);
        let _ = self.state.set("screen_total_h", sh as i32);
    }

    fn call_click_handler(
        &mut self,
        fn_name: &str,
        lx: i32,
        ly: i32,
        root_x: i32,
        root_y: i32,
        theme: &Theme,
    ) -> bool {
        let Ok(f) = self.api.get::<Function>(fn_name) else {
            return false;
        };
        let val = match f.call::<Value>((&self.state, lx, ly, root_x, root_y)) {
            Ok(v) => {
                self.mark_ok();
                v
            }
            Err(e) => {
                eprintln!("[nstk][lua:{}] {} error: {e}", self.id, fn_name);
                self.mark_error();
                return false;
            }
        };
        if let Value::Table(t) = val {
            let px = t.get::<i32>("x").unwrap_or(root_x);
            let py = t.get::<i32>("y").unwrap_or(root_y);
            return self.open_table_overlay(&t, px, py, theme);
        }
        false
    }

    pub fn handle_timer(&mut self, field: &mut Field, theme: &Theme) -> bool {
        let _ = self.timer_fd.wait();
        if self.disabled {
            return false;
        }
        let Ok(f) = self.api.get::<Function>("on_timer") else {
            return false;
        };
        match f.call::<Value>(&self.state) {
            Ok(v) => {
                self.mark_ok();
                if v.as_boolean().unwrap_or(false) {
                    self.render(field, theme);
                    field.invalidate(Invalidate::Recursive);
                    self.refresh_overlay_after_hotkey(theme);
                    return true;
                }
                false
            }
            Err(e) => {
                eprintln!("[nstk][lua:{}] on_timer error: {e}", self.id);
                self.mark_error();
                false
            }
        }
    }

    pub fn handle_click(
        &mut self,
        field: &mut Field,
        lx: i32,
        ly: i32,
        root_x: i32,
        root_y: i32,
        button: u8,
        theme: &Theme,
    ) -> bool {
        if self.disabled {
            return false;
        }
        self.hide_tooltip();
        self.sync_screen_coords(field, root_x, root_y, lx, ly);

        match button {
            3 => self.call_click_handler("right_click", lx, ly, root_x, root_y, theme),
            2 => {
                if !self.call_click_handler("middle_click", lx, ly, root_x, root_y, theme) {
                    self.render(field, theme);
                }
                field.invalidate(Invalidate::Recursive);
                true
            }
            1 => {
                if self.call_click_handler("left_click", lx, ly, root_x, root_y, theme) {
                    return true;
                }
                if field.handle_click(lx, ly, button) {
                    field.invalidate(Invalidate::Recursive);
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    pub fn handle_hover(&mut self, field: &mut Field, lx: i32, ly: i32, root_x: i32, root_y: i32, theme: &Theme) -> bool {
        if self.disabled {
            return false;
        }
        if lx >= 0 && ly >= 0 {
            self.sync_screen_coords(field, root_x, root_y, lx, ly);
        }
        let mut changed = field.handle_hover(lx, ly);

        if let Ok(f) = self.api.get::<Function>("on_hover") {
            match f.call::<Value>((&self.state, lx, ly)) {
                Ok(Value::Table(t)) => {
                    self.mark_ok();
                    let rx = t.get::<i32>("x").unwrap_or(root_x);
                    let ry = t.get::<i32>("y").unwrap_or(root_y);
                    let _ = self.open_table_overlay(&t, rx, ry, theme);
                }
                Ok(v) => {
                    self.mark_ok();
                    if v.as_boolean().unwrap_or(false) {
                        self.render(field, theme);
                        changed = true;
                    }
                }
                Err(e) => {
                    eprintln!("[nstk][lua:{}] on_hover error: {e}", self.id);
                    self.mark_error();
                }
            }
        }

        if changed {
            field.invalidate(Invalidate::Recursive);
        }
        changed
    }

    pub fn handle_scroll(&mut self, field: &mut Field, lx: i32, ly: i32, dir: i32, theme: &Theme) -> bool {
        if self.disabled {
            return false;
        }
        let Ok(f) = self.api.get::<Function>("on_scroll") else {
            return false;
        };
        match f.call::<Value>((&self.state, lx, ly, dir)) {
            Ok(v) => {
                self.mark_ok();
                if v.as_boolean().unwrap_or(false) {
                    self.render(field, theme);
                    field.invalidate(Invalidate::Recursive);
                    return true;
                }
                false
            }
            Err(e) => {
                eprintln!("[nstk][lua:{}] on_scroll error: {e}", self.id);
                self.mark_error();
                false
            }
        }
    }

    pub fn handle_custom_action(&mut self, field: &mut Field, msg: &str, theme: &Theme) -> bool {
        if self.disabled {
            return false;
        }
        if msg == "refresh_icon" {
            self.sync_widget_icon();
            self.render(field, theme);
            field.invalidate(Invalidate::Recursive);
            return true;
        }
        let Ok(f) = self.api.get::<Function>("on_custom_action") else {
            return false;
        };
        match f.call::<Value>((&self.state, msg)) {
            Ok(Value::Table(t)) => {
                self.mark_ok();
                let rx = t.get::<i32>("x").unwrap_or(0);
                let ry = t.get::<i32>("y").unwrap_or(0);
                self.open_table_overlay(&t, rx, ry, theme)
            }
            Ok(v) => {
                self.mark_ok();
                if v.as_boolean().unwrap_or(false) {
                    self.render(field, theme);
                    field.invalidate(Invalidate::Recursive);
                    return true;
                }
                false
            }
            Err(e) => {
                eprintln!("[nstk][lua:{}] on_custom_action error: {e}", self.id);
                self.mark_error();
                false
            }
        }
    }

    pub fn handle_global_hotkey(&mut self, field: &mut Field, ev: &Event, theme: &Theme) -> bool {
        if self.disabled {
            return false;
        }
        let is_capturing = matches!(
            self.overlay.as_ref(),
            Some(ActiveOverlay::Window(win, _)) if win.is_capturing_combo()
        );
        if is_capturing {
            return false;
        }

        let Event::KeyPress(e) = ev else {
            return false;
        };
        let Some((_, action)) = self.hotkeys.match_event(e.detail, u16::from(e.state)) else {
            return false;
        };

        if let Ok(f) = self.api.get::<Function>("on_hotkey") {
            match f.call::<Value>((&self.state, action.as_str())) {
                Ok(v) => {
                    self.mark_ok();
                    if v.as_boolean().unwrap_or(false) {
                        self.render(field, theme);
                        field.invalidate(Invalidate::Recursive);
                    }
                }
                Err(e) => {
                    eprintln!("[nstk][lua:{}] on_hotkey error: {e}", self.id);
                    self.mark_error();
                }
            }
        }
        self.refresh_overlay_after_hotkey(theme);
        true
    }

    pub fn handle_socket_frames(&mut self, field: &mut Field, frames: &[Vec<u8>], theme: &Theme) -> bool {
        if self.disabled {
            return false;
        }

        let mut changed = false;
        for frame in frames {
            if let Ok(val) = serde_json::from_slice::<serde_json::Value>(frame) {
                if val.get("type").and_then(|v| v.as_str()) == Some("theme") {
                    if let Some(data) = val.get("data") {
                        self.apply_theme_json(data, field, theme);
                        changed = true;
                    }
                }
            }
        }

        if let Ok(f) = self.api.get::<Function>("on_socket_ready") {
            *self.incoming_frames.borrow_mut() = frames.to_vec();
            let res = f.call::<()>(&self.state);
            self.incoming_frames.borrow_mut().clear();

            match res {
                Ok(()) => {
                    self.mark_ok();
                    self.render(field, theme);
                    field.invalidate(Invalidate::Recursive);
                    changed = true;
                }
                Err(e) => {
                    eprintln!("[nstk][lua:{}] on_socket_ready error: {e}", self.id);
                    self.mark_error();
                }
            }
        }

        changed
    }
}
