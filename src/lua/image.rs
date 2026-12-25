//! `img:load(path, size[, filter])` — загрузка изображений из Lua.

use std::path::Path;
use std::sync::Arc;

use mlua::{Lua, Table, UserData, UserDataMethods, Value};

use crate::img::{Filter, ImageLoader};

pub struct LuaImage {
    pub loader: Arc<ImageLoader>,
}

impl UserData for LuaImage {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method(
            "load",
            |lua, this, (path, size, filter): (String, u32, Option<String>)| {
                let path = Path::new(&path);
                let filter = filter
                    .as_deref()
                    .map(Filter::from_str)
                    .unwrap_or(Filter::Bilinear);

                match this.loader.load(path, size, filter) {
                    Some(pixels) => {
                        let t = lua.create_table()?;
                        for (i, &px) in pixels.iter().enumerate() {
                            t.set(i + 1, px)?;
                        }
                        Ok(Value::Table(t))
                    }
                    None => Ok(Value::Nil),
                }
            },
        );
    }
}

pub fn install(_lua: &Lua, globals: &Table) -> mlua::Result<()> {
    let loader = crate::img::global();
    globals.set("img", LuaImage { loader })?;
    Ok(())
}
