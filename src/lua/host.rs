//! Регистрация хост-объекта в глобальном пространстве Lua без прямого `mlua` в приложении.

use mlua::{Table, Value};

use super::ScriptEngine;

pub enum HostArg {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<String>),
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

    pub fn set_prop(&self, key: &str, val: HostArg) {
        let v = match val {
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
}

pub fn set_host_prop(engine: &ScriptEngine, obj_name: &str, key: &str, val: HostArg) {
    if let Ok(tbl) = engine.globals().get::<Table>(obj_name) {
        let host = HostObject { engine, tbl };
        host.set_prop(key, val);
    }
}
