//! Типовой хост Lua-виджетов приложения (`widgets/*/widget.lua`): загрузка, вызов хуков, декорации и диалоги.

use std::path::{Path, PathBuf};

use mlua::{Function, MultiValue, RegistryKey, Table, Value};

use crate::field::Field;
use crate::geometry::Rect;
use crate::popup_window::PopupWindow;

use super::field::{build_field, BuildContext};
use super::json::json_to_lua;
use super::sandbox::{create_isolated_env, load_chunk_isolated};
use super::ScriptEngine;

pub struct AppWidgetHost {
    pub engine: ScriptEngine,
    pub widgets: Vec<(String, Table)>,
}

fn spec_has_input(t: &Table) -> bool {
    if t.get::<bool>("__input").unwrap_or(false) {
        return true;
    }
    if let Ok(children_t) = t.get::<Table>("children") {
        for pair in children_t.sequence_values::<Table>() {
            if let Ok(child_t) = pair {
                if spec_has_input(&child_t) {
                    return true;
                }
            }
        }
    }
    false
}

impl AppWidgetHost {
    pub fn new(engine: ScriptEngine) -> Self {
        Self {
            engine,
            widgets: Vec::new(),
        }
    }

    pub fn load_dir(&mut self, dir: &Path) {
        self.widgets.clear();
        eprintln!("[nstk][app_host] loading widgets from {:?}", dir);
        let Ok(entries) = std::fs::read_dir(dir) else {
            eprintln!("[nstk][app_host] read_dir failed for {:?}", dir);
            return;
        };
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        paths.sort();

        for p in paths {
            let id = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("widget")
                .to_string();
            let script = p.join("widget.lua");
            if !script.exists() {
                continue;
            }
            let Ok(env) = create_isolated_env(&self.engine) else {
                eprintln!("[nstk][app_host] create_isolated_env failed for '{}'", id);
                continue;
            };
            match load_chunk_isolated(&self.engine, &script, &id, env) {
                Ok(Value::Table(tbl)) => {
                    eprintln!("[nstk][app_host] loaded widget '{}'", id);
                    self.widgets.push((id, tbl));
                }
                Ok(_) => {
                    eprintln!("[nstk][lua] widget '{}' did not return a table", id);
                }
                Err(e) => {
                    eprintln!("[nstk][lua] error loading '{}': {e}", id);
                }
            }
        }
        eprintln!("[nstk][app_host] total loaded: {}", self.widgets.len());
    }

    pub fn widget_count(&self) -> usize {
        self.widgets.len()
    }

    pub fn call_hook_json_single(&self, idx: usize, hook: &str, arg: &serde_json::Value) {
        let Some((id, tbl)) = self.widgets.get(idx) else {
            return;
        };
        let Ok(func) = tbl.get::<Function>(hook) else {
            return;
        };
        let Ok(val) = json_to_lua(&self.engine, arg) else {
            return;
        };
        if let Err(e) = func.call::<()>(val) {
            eprintln!("[nstk][lua:{}] {} error: {e}", id, hook);
        }
    }

    pub fn call_hook_i32_pair(&self, hook: &str, a: i32, b: i32) {
        for (id, tbl) in &self.widgets {
            if let Ok(func) = tbl.get::<Function>(hook) {
                if let Err(e) = func.call::<()>((a, b)) {
                    eprintln!("[nstk][lua:{}] {} error: {e}", id, hook);
                }
            }
        }
    }

    pub fn call_hook_i32_pair_u8(&self, hook: &str, a: i32, b: i32, c: u8) {
        for (id, tbl) in &self.widgets {
            if let Ok(func) = tbl.get::<Function>(hook) {
                if let Err(e) = func.call::<()>((a, b, c)) {
                    eprintln!("[nstk][lua:{}] {} error: {e}", id, hook);
                }
            }
        }
    }

    pub fn call_hook_str_bool(&self, hook: &str, arg: &str) -> bool {
        let mut handled = false;
        for (id, tbl) in &self.widgets {
            if let Ok(func) = tbl.get::<Function>(hook) {
                match func.call::<Value>(arg) {
                    Ok(Value::Boolean(true)) => {
                        eprintln!("[nstk][lua:{}] {}('{}') -> true", id, hook, arg);
                        handled = true;
                    }
                    Ok(other) => {
                        eprintln!("[nstk][lua:{}] {}('{}') -> {:?}", id, hook, arg, other);
                    }
                    Err(e) => eprintln!("[nstk][lua:{}] {} error: {e}", id, hook),
                }
            }
        }
        handled
    }

    pub fn call_hook_u8_u16_bool(&self, hook: &str, a: u8, b: u16) -> bool {
        let mut handled = false;
        for (id, tbl) in &self.widgets {
            if let Ok(func) = tbl.get::<Function>(hook) {
                match func.call::<Value>((a, b)) {
                    Ok(Value::Boolean(true)) => handled = true,
                    Err(e) => eprintln!("[nstk][lua:{}] {} error: {e}", id, hook),
                    _ => {}
                }
            }
        }
        handled
    }

    pub fn dispatch_custom_event(&self, name: &str, keys: Vec<RegistryKey>) {
        let mut vals = Vec::with_capacity(keys.len());
        for k in &keys {
            if let Ok(v) = self.engine.registry_value::<Value>(k) {
                vals.push(v);
            }
        }
        for k in keys {
            let _ = self.engine.remove_registry_value(k);
        }

        for (id, tbl) in &self.widgets {
            if let Ok(func) = tbl.get::<Function>("on_event") {
                let mut mv = MultiValue::new();
                mv.push_back(Value::String(self.engine.create_string(name).unwrap()));
                for v in &vals {
                    mv.push_back(v.clone());
                }
                if let Err(e) = func.call::<()>(mv) {
                    eprintln!("[nstk][lua:{}] on_event('{}') error: {e}", id, name);
                }
            }
        }
    }

    pub fn invoke_callback(&self, key: RegistryKey) {
        if let Ok(func) = self.engine.registry_value::<Function>(&key) {
            if let Err(e) = func.call::<()>(()) {
                eprintln!("[nstk][lua] callback error: {e}");
            }
        }
        let _ = self.engine.remove_registry_value(key);
    }

    pub fn remove_key(&self, key: RegistryKey) {
        let _ = self.engine.remove_registry_value(key);
    }

    pub fn gc_step(&self) {
        let _ = self.engine.gc_step();
    }

    pub fn render_into_container(
        &self,
        hook: &str,
        arg: &serde_json::Value,
        parent_w: i32,
        parent_h: i32,
        container: &mut Field,
    ) -> Vec<(Rect, String)> {
        let Ok(wt) = json_to_lua(&self.engine, arg) else {
            return Vec::new();
        };

        let mut ctx = BuildContext {
            origin: (0, 0),
            parent_size: Some((parent_w, parent_h)),
            state: None,
            use_anchor: true,
            update_existing: false,
            cursor_zones: Vec::new(),
        };

        for (id, tbl) in &self.widgets {
            let Ok(func) = tbl.get::<Function>(hook) else {
                continue;
            };
            match func.call::<Value>(wt.clone()) {
                Ok(Value::Table(spec)) => {
                    let child = build_field(&spec, &mut ctx);
                    container.add_child(child);
                }
                Ok(_) => {}
                Err(e) => {
                    eprintln!("[nstk][lua:{}] {} error: {e}", id, hook);
                }
            }
        }
        ctx.cursor_zones
    }

    pub fn build_dialog_from_key(
        &self,
        key: RegistryKey,
        default_w: i32,
        default_h: i32,
        dlg: &mut PopupWindow,
    ) -> Option<(i32, i32, i32, i32)> {
        let spec: Table = self.engine.registry_value(&key).ok()?;
        let x = spec.get::<i32>("x").unwrap_or(-1);
        let y = spec.get::<i32>("y").unwrap_or(-1);
        let dw = spec.get::<i32>("w").unwrap_or(default_w).max(100);
        let dh = spec.get::<i32>("h").unwrap_or(default_h).max(80);

        let default_grab = spec_has_input(&spec) || dlg.grabs_keyboard();
        let grab_kbd = spec
            .get::<Option<bool>>("grab_keyboard")
            .ok()
            .flatten()
            .unwrap_or(default_grab);
        dlg.set_grab_keyboard(grab_kbd);

        if let Ok(Some(close_out)) = spec.get::<Option<bool>>("close_on_outside_click") {
            dlg.set_close_on_outside_click(close_out);
        }

        let mut ctx = BuildContext {
            origin: (0, 0),
            parent_size: Some((dw, dh)),
            state: None,
            use_anchor: true,
            update_existing: false,
            cursor_zones: Vec::new(),
        };

        let mut root_field = build_field(&spec, &mut ctx);
        root_field.set_position(0, 0);
        dlg.add_child(root_field);

        let _ = self.engine.remove_registry_value(key);
        let _ = self.engine.gc_step();
        Some((x, y, dw, dh))
    }
}
