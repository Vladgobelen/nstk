//! Загрузка декларативных Lua-конфигов без прямого использования `mlua` в приложениях.

use std::collections::HashMap;
use std::path::Path;

use mlua::{Lua, Table, Value};

use super::sandbox::create_isolated_env;

#[derive(Debug, Clone)]
pub enum ConfigValue {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Table(HashMap<String, ConfigValue>),
}

impl ConfigValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            ConfigValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            ConfigValue::Int(i) => Some(*i),
            ConfigValue::Float(f) => Some(*f as i64),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            ConfigValue::Float(f) => Some(*f),
            ConfigValue::Int(i) => Some(*i as f64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ConfigValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_table(&self) -> Option<&HashMap<String, ConfigValue>> {
        match self {
            ConfigValue::Table(t) => Some(t),
            _ => None,
        }
    }
}

fn lua_to_config(val: Value) -> Option<ConfigValue> {
    match val {
        Value::Integer(i) => Some(ConfigValue::Int(i)),
        Value::Number(n) => Some(ConfigValue::Float(n)),
        Value::String(s) => Some(ConfigValue::Str(s.to_str().ok()?.to_string())),
        Value::Boolean(b) => Some(ConfigValue::Bool(b)),
        Value::Table(t) => {
            let mut map = HashMap::new();
            for pair in t.pairs::<String, Value>().flatten() {
                if let Some(cv) = lua_to_config(pair.1) {
                    map.insert(pair.0, cv);
                }
            }
            Some(ConfigValue::Table(map))
        }
        _ => None,
    }
}

pub fn eval_config_file(
    lua: &Lua,
    path: &Path,
) -> Result<HashMap<String, ConfigValue>, Box<dyn std::error::Error>> {
    let env = create_isolated_env(lua)?;
    let chunk = lua.load(path).set_environment(env).into_function()?;
    let tbl: Table = chunk.call(())?;
    let mut out = HashMap::new();
    for pair in tbl.pairs::<String, Value>() {
        let (k, v) = pair?;
        if let Some(cv) = lua_to_config(v) {
            out.insert(k, cv);
        }
    }
    Ok(out)
}
