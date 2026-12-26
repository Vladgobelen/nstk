//! Регистрация хост-объекта и вызов виджетов без прямого `mlua` в приложениях.

use std::collections::HashMap;

use mlua::{Function, RegistryKey, Table, Value, Variadic};

use super::json::{json_to_lua, lua_to_json};
use super::ScriptEngine;

pub type ScriptValueKey = RegistryKey;

pub enum HostArg {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<String>),
    Json(serde_json::Value),
}

pub struct HostObject<'a> {
    engine: &'a ScriptEngine,
    tbl: Table,
}

impl<'a> HostObject<'a> {
    pub fn new(engine: &'a ScriptEngine, name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let tbl = engine.create_table()?;
        engine.globals().set(name, tbl.clone())?;
        Ok(Self { engine, tbl })
    }

    pub fn eval_snippet(&self, code: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.engine.load(code).exec()?;
        Ok(())
    }

    pub fn set_prop(&self, key: &str, val: HostArg) {
        let v = match val {
            HostArg::Null => Ok(Value::Nil),
            HostArg::Bool(b) => Ok(Value::Boolean(b)),
            HostArg::Int(i) => Ok(Value::Integer(i)),
            HostArg::Float(f) => Ok(Value::Number(f)),
            HostArg::Str(s) => self.engine.create_string(&s).map(Value::String),
            HostArg::List(items) => self.engine.create_table().and_then(|t| {
                for (i, item) in items.iter().enumerate() {
                    t.set(i + 1, item.as_str())?;
                }
                Ok(Value::Table(t))
            }),
            HostArg::Json(j) => json_to_lua(self.engine, &j),
        };
        if let Ok(lua_val) = v {
            let _ = self.tbl.set(key, lua_val);
        }
    }

    pub fn add_fn0<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn() + 'static,
    {
        let func = self.engine.create_function(move |_, _this: Table| {
            f();
            Ok(())
        })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn1_bool<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(bool) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, v): (Table, bool)| {
                f(v);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn1_u32<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(u32) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, id): (Table, u32)| {
                f(id);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn1_str<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(String) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, s): (Table, String)| {
                f(s);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn1_opt_str<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(Option<String>) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, s): (Table, Option<String>)| {
                f(s);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn2_u32_str<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(u32, String) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, id, s): (Table, u32, String)| {
                f(id, s);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn2_u32_bool<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(u32, bool) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, id, b): (Table, u32, bool)| {
                f(id, b);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn2_str_bool<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(String, bool) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, s, b): (Table, String, bool)| {
                f(s, b);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn2_str_str<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(String, String) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, a, b): (Table, String, String)| {
                f(a, b);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn3_u32_str_json<F>(
        &self,
        name: &str,
        f: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(u32, String, serde_json::Value) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, id, k, v): (Table, u32, String, Value)| {
                f(id, k, lua_to_json(&v));
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn5_u32_i32x4<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(u32, i32, i32, i32, i32) + 'static,
    {
        let func = self.engine.create_function(
            move |_, (_this, id, a, b, c, d): (Table, u32, i32, i32, i32, i32)| {
                f(id, a, b, c, d);
                Ok(())
            },
        )?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn_map_str<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(HashMap<String, String>) + 'static,
    {
        let func = self
            .engine
            .create_function(move |_, (_this, tbl): (Table, Table)| {
                let mut map = HashMap::new();
                for pair in tbl.pairs::<String, String>() {
                    if let Ok((k, v)) = pair {
                        let a = k.trim();
                        let c = v.trim();
                        if !a.is_empty() && !c.is_empty() {
                            map.insert(a.to_string(), c.to_string());
                        }
                    }
                }
                f(map);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn_list_str<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn() -> Vec<String> + 'static,
    {
        let func = self.engine.create_function(move |lua, _this: Table| {
            let out = lua.create_table()?;
            for (i, item) in f().into_iter().enumerate() {
                out.set(i + 1, item)?;
            }
            Ok(out)
        })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn_u32_ret_json<F>(
        &self,
        name: &str,
        f: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(u32) -> serde_json::Value + 'static,
    {
        let func = self
            .engine
            .create_function(move |lua, (_this, id): (Table, u32)| json_to_lua(lua, &f(id)))?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn_ret_json<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn() -> serde_json::Value + 'static,
    {
        let func = self
            .engine
            .create_function(move |lua, _this: Table| json_to_lua(lua, &f()))?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn_ret_i32_pair<F>(
        &self,
        name: &str,
        f: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn() -> (i32, i32) + 'static,
    {
        let func = self.engine.create_function(move |_, _this: Table| Ok(f()))?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn_emit<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(String, Vec<ScriptValueKey>) + 'static,
    {
        let func = self.engine.create_function(
            move |lua, (_this, ev_name, args): (Table, String, Variadic<Value>)| {
                let mut keys = Vec::with_capacity(args.len());
                for v in args {
                    keys.push(lua.create_registry_value(v)?);
                }
                f(ev_name, keys);
                Ok(())
            },
        )?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn_store_spec<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(String, ScriptValueKey) + 'static,
    {
        let func = self
            .engine
            .create_function(move |lua, (_this, dlg_name, spec): (Table, String, Table)| {
                let key = lua.create_registry_value(spec)?;
                f(dlg_name, key);
                Ok(())
            })?;
        self.tbl.set(name, func)?;
        Ok(())
    }

    pub fn add_fn_open_popup<F>(&self, name: &str, f: F) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Fn(i32, i32, Vec<(String, Option<String>, bool, Option<ScriptValueKey>)>) + 'static,
    {
        let func = self.engine.create_function(
            move |lua, (_this, x, y, items_tbl): (Table, i32, i32, Table)| {
                let mut items = Vec::new();
                for pair in items_tbl.sequence_values::<Table>() {
                    let it = pair?;
                    let is_sep = it.get::<bool>("separator").unwrap_or(false);
                    let label = it.get::<String>("label").unwrap_or_default();
                    let shortcut = it.get::<String>("shortcut").ok();
                    let on_click = it
                        .get::<Function>("on_click")
                        .ok()
                        .and_then(|func| lua.create_registry_value(func).ok());
                    items.push((label, shortcut, is_sep, on_click));
                }
                f(x, y, items);
                Ok(())
            },
        )?;
        self.tbl.set(name, func)?;
        Ok(())
    }
}

pub fn set_host_prop(engine: &ScriptEngine, obj_name: &str, key: &str, val: HostArg) {
    if let Ok(tbl) = engine.globals().get::<Table>(obj_name) {
        let host = HostObject { engine, tbl };
        host.set_prop(key, val);
    }
}
