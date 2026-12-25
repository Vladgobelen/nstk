//! `Color.rgb` / `Color.rgba` и разбор 24/32-битного цвета из Lua.

use mlua::{Lua, Table, Value};

use crate::color::Color;

pub fn install(lua: &Lua, globals: &Table) -> mlua::Result<()> {
    let color_tbl = lua.create_table()?;
    let rgb = lua.create_function(|_, (r, g, b): (u8, u8, u8)| {
        Ok(0xFF00_0000u32 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    })?;
    let rgba = lua.create_function(|_, (r, g, b, a): (u8, u8, u8, u8)| {
        Ok(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    })?;
    color_tbl.set("rgb", rgb)?;
    color_tbl.set("rgba", rgba)?;
    globals.set("Color", color_tbl)?;
    Ok(())
}

pub fn parse_u32_color(v: u32) -> Color {
    if v == 0 {
        Color::TRANSPARENT
    } else if v > 0x00FF_FFFF {
        Color(v)
    } else {
        Color(0xFF00_0000 | v)
    }
}

pub fn read_color(t: &Table, key: &str) -> Option<Color> {
    match t.get::<Value>(key).ok()? {
        Value::Integer(i) => Some(parse_u32_color(i as u32)),
        Value::Number(n) => Some(parse_u32_color(n as i64 as u32)),
        _ => None,
    }
}
