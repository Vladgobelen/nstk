//! Изолированное окружение `_ENV` для загрузки Lua-скриптов поверх единого `Rc<Lua>`.

use std::path::Path;

use mlua::{Lua, Table, Value};

pub fn create_isolated_env(lua: &Lua) -> mlua::Result<Table> {
    let env = lua.create_table()?;
    let meta = lua.create_table()?;
    meta.set("__index", lua.globals())?;
    env.set_metatable(Some(meta))?;
    Ok(env)
}

pub fn load_chunk_isolated(
    lua: &Lua,
    path: &Path,
    name: &str,
    env: Table,
) -> mlua::Result<Value> {
    let chunk = lua.load(path).set_name(name).set_environment(env).into_function()?;
    chunk.call(())
}
