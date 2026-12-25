//! Безопасные файловые операции для Lua-скриптов (`fs.mkdir`, `fs.remove`, `fs.exists`).

use std::path::Path;

use mlua::{Lua, Table};

pub fn install(lua: &Lua, globals: &Table) -> mlua::Result<()> {
    let fs_t = lua.create_table()?;

    fs_t.set(
        "mkdir",
        lua.create_function(|_, path: String| {
            Ok(std::fs::create_dir_all(Path::new(&path)).is_ok())
        })?,
    )?;

    fs_t.set(
        "remove",
        lua.create_function(|_, path: String| {
            let p = Path::new(&path);
            if p.is_dir() {
                Ok(std::fs::remove_dir_all(p).is_ok())
            } else if p.exists() {
                Ok(std::fs::remove_file(p).is_ok())
            } else {
                Ok(true)
            }
        })?,
    )?;

    fs_t.set(
        "exists",
        lua.create_function(|_, path: String| Ok(Path::new(&path).exists()))?,
    )?;

    globals.set("fs", fs_t)?;
    Ok(())
}
