//! Единый Lua-движок декларативного UI в `nstk`.

pub mod color;
pub mod field;
pub mod fs;
pub mod helpers;
pub mod image;
pub mod input;
pub mod ipc;
pub mod json;
pub mod menu;
pub mod popup;
pub mod sandbox;
pub mod slider;

use std::path::Path;
use std::rc::Rc;

use mlua::{Lua, Table};

pub use field::{apply_table_to_field, build_field, sync_popup_from_table, BuildContext};
pub use json::{json_to_lua, lua_to_json};
pub use menu::build_and_open_popup_menu;
pub use popup::{build_popup_window, open_lua_popup, LuaPopup};
pub use sandbox::{create_isolated_env, load_chunk_isolated};

/// Создать общий экземпляр `Rc<Lua>` со всеми базовыми примитивами тулкита:
/// `Color`, `img`, `json`, `fs`, `ipc_request`, `popup_pos_near_widget`, `edge_radii`, `field`, `slider`, `input`, `eprintln`.
pub fn create_engine(package_paths: &[&Path]) -> Result<Rc<Lua>, Box<dyn std::error::Error>> {
    let lua = Rc::new(Lua::new());
    let globals = lua.globals();

    if !package_paths.is_empty() {
        if let Ok(pkg) = globals.get::<Table>("package") {
            let cur_path: String = pkg.get("path").unwrap_or_default();
            let mut parts = Vec::with_capacity(package_paths.len() * 2 + 1);
            for dir in package_paths {
                parts.push(format!("{}/?.lua", dir.display()));
                parts.push(format!("{}/?/init.lua", dir.display()));
            }
            if !cur_path.is_empty() {
                parts.push(cur_path);
            }
            let _ = pkg.set("path", parts.join(";"));
        }
    }

    let eprint = lua.create_function(|_, args: mlua::Variadic<mlua::Value>| {
        let mut parts = Vec::with_capacity(args.len());
        for v in args {
            let s = match v {
                mlua::Value::String(s) => s.to_string_lossy().to_string(),
                mlua::Value::Integer(n) => n.to_string(),
                mlua::Value::Number(n) => n.to_string(),
                mlua::Value::Boolean(b) => b.to_string(),
                mlua::Value::Nil => "nil".into(),
                _ => format!("{v:?}"),
            };
            parts.push(s);
        }
        eprintln!("{}", parts.join(" "));
        Ok(())
    })?;
    globals.set("eprintln", eprint)?;

    color::install(&lua, &globals)?;
    image::install(&lua, &globals)?;
    json::install(&lua, &globals)?;
    fs::install(&lua, &globals)?;
    ipc::install(&lua, &globals)?;
    helpers::install(&lua, &globals)?;
    field::install(&lua, &globals)?;
    slider::install(&lua, &globals)?;
    input::install(&lua, &globals)?;

    Ok(lua)
}
