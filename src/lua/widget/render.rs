//! Отрисовка `LuaWidget` в `Field` и применение темы `DeTheme`.

use mlua::{Function, Table, Value};

use crate::color::Color;
use crate::field::{Field, Invalidate, Theme};
use crate::geometry::Rect;
use crate::popup_window::PopupWindowStyle;

use super::super::field::{apply_table_to_field, BuildContext};
use super::super::field_diff::sync_popup_from_table;
use super::super::json::json_to_lua;
use super::{ActiveOverlay, LuaWidget};

impl LuaWidget {
    pub fn render(&mut self, field: &mut Field, _theme: &Theme) {
        if self.disabled {
            return;
        }
        let Ok(render_fn) = self.api.get::<Function>("render") else {
            return;
        };
        let area = Rect::new(0, 0, field.w, field.h);
        let Ok(area_t) = self.lua.create_table() else {
            return;
        };
        let _ = area_t.set("x", area.x);
        let _ = area_t.set("y", area.y);
        let _ = area_t.set("w", area.w);
        let _ = area_t.set("h", area.h);

        let result: Value = match render_fn.call((&self.state, &area_t)) {
            Ok(v) => {
                self.mark_ok();
                v
            }
            Err(e) => {
                eprintln!("[nstk][lua:{}] render error: {e}", self.id);
                self.mark_error();
                return;
            }
        };

        if let Value::Table(t) = result {
            let has_pos = t.get::<i32>("x").is_ok() && t.get::<i32>("y").is_ok();
            let (x, y) = (field.x, field.y);

            let mut ctx = BuildContext {
                state: Some(self.state.clone()),
                ..Default::default()
            };
            apply_table_to_field(&t, field, &mut ctx);

            if !has_pos {
                field.set_position(x, y);
            }
        }
        let _ = self.lua.gc_step();
    }

    pub fn apply_theme_json(&mut self, data: &serde_json::Value, field: &mut Field, theme: &Theme) {
        let panel_bg = data.get("panel_bg").and_then(|v| v.as_u64()).unwrap_or(0xFF202020) as u32;
        let panel_fg = data.get("panel_fg").and_then(|v| v.as_u64()).unwrap_or(0xFFFFFFFF) as u32;
        let button_hover = data.get("button_hover").and_then(|v| v.as_u64()).unwrap_or(0xFF3E4A68) as u32;
        let button_pressed = data.get("button_pressed").and_then(|v| v.as_u64()).unwrap_or(0xFF323C56) as u32;
        let accent = data.get("accent").and_then(|v| v.as_u64()).unwrap_or(0xFF6888C0) as u32;
        let border = data.get("border").and_then(|v| v.as_u64()).unwrap_or(0xFF4A4E5E) as u32;
        let popup_bg = data
            .get("popup_bg")
            .and_then(|v| v.as_u64())
            .unwrap_or(panel_bg as u64) as u32;

        self.last_panel_bg = panel_bg;
        self.popup_style.bg = Color(popup_bg);
        self.popup_style.bg_hover = Color(button_hover);
        self.popup_style.bg_pressed = Color(button_pressed);
        self.popup_style.border = Color(border);
        self.popup_style.border_hover = Color(accent);
        self.popup_style.text_color = Color(panel_fg);

        self.tooltip_style.bg = Color(popup_bg);
        self.tooltip_style.border = Color(border);
        self.tooltip_style.text_color = Color(panel_fg);
        if let Some(tt) = self.tooltip.as_mut() {
            tt.set_style(self.tooltip_style);
        }

        if let Ok(val) = json_to_lua(&self.lua, data) {
            let _ = self.state.set("theme", val);
        }

        self.sync_widget_icon();
        self.render(field, theme);

        if let Some(ActiveOverlay::Window(win, spec_opt)) = self.overlay.as_mut() {
            win.set_style(PopupWindowStyle {
                bg: self.popup_style.bg,
                border: self.popup_style.border,
                border_width: self.popup_style.border_width,
                radius: (6, 6, 6, 6),
            });
            if let Some((tbl_key, state_key)) = spec_opt {
                if let (Ok(tbl), Ok(st)) = (
                    self.lua.registry_value::<Table>(tbl_key),
                    self.lua.registry_value::<Table>(state_key),
                ) {
                    if let Ok(on_th) = tbl.get::<Function>("on_theme_changed") {
                        let _ = on_th.call::<()>(&st);
                    }
                    sync_popup_from_table(&tbl, &mut win.field, Some(&st));
                }
            }
            win.field.invalidate(Invalidate::Recursive);
            win.render_if_dirty(theme);
        }
    }
}
