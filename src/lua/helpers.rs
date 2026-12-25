//! Общие UI-хелперы для Lua: позиция попапа рядом с виджетом, радиусы и общие пути NSDE.

use std::path::PathBuf;

use mlua::{Lua, Table};

use crate::de_theme::{config_dir, icons_cache_dir};
use crate::geometry::edge_corner_radii;

fn panel_config_dir() -> PathBuf {
    if let Ok(p) = std::env::var("NSPANEL_CONFIG") {
        if let Some(parent) = PathBuf::from(p).parent() {
            return parent.to_path_buf();
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("nspanel");
        }
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    home.join(".config/nspanel")
}

pub fn install(lua: &Lua, globals: &Table) -> mlua::Result<()> {
    let pos_fn = lua.create_function(
        |_, (state, pop_w, pop_h, offset_along): (Table, i32, i32, Option<i32>)| {
            let pos: String = state.get("panel_position").unwrap_or_else(|_| "top".into());
            let wx: i32 = state.get("screen_x").unwrap_or(0);
            let wy: i32 = state.get("screen_y").unwrap_or(0);
            let ww: i32 = state.get("screen_w").unwrap_or(28);
            let wh: i32 = state.get("screen_h").unwrap_or(28);
            let sw: i32 = state.get("screen_total_w").unwrap_or(1920);
            let sh: i32 = state.get("screen_total_h").unwrap_or(1080);

            let (mut px, mut py) = if let Some(off) = offset_along {
                match pos.as_str() {
                    "top" => (wx + off, wy + wh + 4),
                    "bottom" => (wx + off, wy - pop_h - 4),
                    "left" => (wx + ww + 4, wy + off),
                    _ => (wx - pop_w - 4, wy + off),
                }
            } else {
                match pos.as_str() {
                    "top" => (wx + (ww - pop_w) / 2, wy + wh + 4),
                    "bottom" => (wx + (ww - pop_w) / 2, wy - pop_h - 4),
                    "left" => (wx + ww + 4, wy + (wh - pop_h) / 2),
                    _ => (wx - pop_w - 4, wy + (wh - pop_h) / 2),
                }
            };

            if px + pop_w > sw {
                px = (sw - pop_w).max(0);
            }
            if py + pop_h > sh {
                py = (sh - pop_h).max(0);
            }
            px = px.max(0);
            py = py.max(0);
            Ok((px, py))
        },
    )?;
    globals.set("popup_pos_near_widget", pos_fn)?;

    let radii_fn = lua.create_function(|lua, (pos, r): (String, i32)| {
        let (tl, tr, br, bl) = edge_corner_radii(&pos, r);
        let t = lua.create_table()?;
        t.set("tl", tl)?;
        t.set("tr", tr)?;
        t.set("br", br)?;
        t.set("bl", bl)?;
        Ok(t)
    })?;
    globals.set("edge_radii", radii_fn)?;

    let paths_t = lua.create_table()?;
    paths_t.set("config_dir", config_dir().to_string_lossy().as_ref())?;
    paths_t.set(
        "panel_config_dir",
        panel_config_dir().to_string_lossy().as_ref(),
    )?;
    paths_t.set(
        "icons_cache_dir",
        icons_cache_dir().to_string_lossy().as_ref(),
    )?;
    globals.set("nsde_paths", paths_t)?;

    Ok(())
}
