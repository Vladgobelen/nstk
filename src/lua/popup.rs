//! Диспетчеризация всплывающих окон (`popup`, `popup_menu`, `close_popup`) из Lua в `nstk`.

use std::rc::Rc;

use mlua::{Function, Table};

use crate::field::Invalidate;
use crate::popup_menu::{PopupMenu, PopupStyle};
use crate::popup_window::{PopupWindow, PopupWindowStyle};
use crate::x11::X11Backend;

use super::field::{apply_table_to_field, BuildContext};
use super::field_diff::sync_popup_from_table;
use super::input::build_input;
use super::menu::build_and_open_popup_menu;
use super::slider::build_slider;

pub enum LuaPopup {
    None,
    Close,
    Menu(PopupMenu),
    Window(PopupWindow),
}

fn read_window_radius(t: &Table, default: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    if let Ok(rt) = t.get::<Table>("window_radius") {
        let tl: i32 = rt.get("tl").unwrap_or(0);
        let tr: i32 = rt.get("tr").unwrap_or(0);
        let br: i32 = rt.get("br").unwrap_or(0);
        let bl: i32 = rt.get("bl").unwrap_or(0);
        (tl.max(0), tr.max(0), br.max(0), bl.max(0))
    } else if let Ok(r) = t.get::<i32>("window_radius") {
        let r = r.max(0);
        (r, r, r, r)
    } else {
        default
    }
}

pub fn build_popup_window(
    x11: Rc<X11Backend>,
    t: &Table,
    default_x: i32,
    default_y: i32,
    style: PopupWindowStyle,
    state: Option<&Table>,
) -> Result<PopupWindow, Box<dyn std::error::Error>> {
    let px = t.get::<i32>("x").unwrap_or(default_x);
    let py = t.get::<i32>("y").unwrap_or(default_y);
    let w: u16 = t.get("w").unwrap_or(240);
    let h: u16 = t.get("h").unwrap_or(120);
    let grab: bool = t.get::<Option<bool>>("grab_pointer").ok().flatten().unwrap_or(true);
    let grab_kbd: bool = t.get::<Option<bool>>("grab_keyboard").ok().flatten().unwrap_or(true);
    let close_outside: bool = t
        .get::<Option<bool>>("close_on_outside_click")
        .ok()
        .flatten()
        .unwrap_or(true);

    let mut popup = PopupWindow::new(x11, px, py, w, h, grab, style)?;
    popup.set_grab_keyboard(grab_kbd);
    popup.set_close_on_outside_click(close_outside);

    if let Ok(children_t) = t.get::<Table>("children") {
        let mut ctx = BuildContext {
            state: state.cloned(),
            ..Default::default()
        };
        for pair in children_t.sequence_values::<Table>() {
            let Ok(child_t) = pair else { continue };
            if child_t.get::<bool>("__slider").unwrap_or(false) {
                let init_v = child_t.get::<f64>("value").unwrap_or(0.0);
                let _ = child_t.set("_synced_value", init_v);
                if let Some(s) = build_slider(&child_t) {
                    popup.add_child(s.into_field());
                }
            } else if child_t.get::<bool>("__input").unwrap_or(false) {
                popup.add_child(build_input(&child_t).into_field());
            } else {
                let mut child = crate::Field::new(0, 0, 1, 1);
                apply_table_to_field(&child_t, &mut child, &mut ctx);
                popup.add_child(child);
            }
        }
    }

    let tbl_sync = t.clone();
    let st_sync = state.cloned();
    let cap_flag = popup.capture_flag();
    popup.set_on_after_input(move |fld| {
        if let Some(ref st) = st_sync {
            let active = st
                .get::<String>("capturing_hotkey")
                .map(|s| !s.is_empty())
                .unwrap_or(false)
                || st.get::<bool>("capturing_hotkey").unwrap_or(false);
            cap_flag.set(active);
        }
        sync_popup_from_table(&tbl_sync, fld, st_sync.as_ref());
        fld.invalidate(Invalidate::Recursive);
    });

    if let Ok(on_cap) = t.get::<Function>("on_hotkey_captured") {
        let tbl_cap = t.clone();
        let st_cap = state.cloned();
        popup.set_on_combo_captured(move |fld, combo_opt| {
            if let Some(ref st) = st_cap {
                let act = st.get::<String>("capturing_hotkey").unwrap_or_default();
                let _ = st.set("capturing_hotkey", "");
                let _ = on_cap.call::<()>((st, act, combo_opt));
            } else {
                let _ = on_cap.call::<()>(combo_opt);
            }
            sync_popup_from_table(&tbl_cap, fld, st_cap.as_ref());
            fld.invalidate(Invalidate::Recursive);
        });
    }

    popup.open()?;
    Ok(popup)
}

pub fn open_lua_popup<F>(
    x11: Rc<X11Backend>,
    t: &Table,
    root_x: i32,
    root_y: i32,
    menu_style: PopupStyle,
    default_win_radius: (i32, i32, i32, i32),
    default_item_radius: (i32, i32, i32, i32),
    state: Option<&Table>,
    on_custom_action: F,
) -> Result<LuaPopup, Box<dyn std::error::Error>>
where
    F: FnMut(&str) + 'static,
{
    let window_type: String = t.get("window_type").unwrap_or_default();
    match window_type.as_str() {
        "close_popup" => Ok(LuaPopup::Close),
        "popup" => {
            let win_style = PopupWindowStyle {
                bg: menu_style.bg,
                border: menu_style.border,
                border_width: menu_style.border_width,
                radius: read_window_radius(t, (6, 6, 6, 6)),
            };
            let win = build_popup_window(x11, t, root_x, root_y, win_style, state)?;
            Ok(LuaPopup::Window(win))
        }
        "popup_menu" => {
            let menu = build_and_open_popup_menu(
                x11,
                t,
                root_x,
                root_y,
                menu_style,
                default_win_radius,
                default_item_radius,
                on_custom_action,
            )?;
            Ok(LuaPopup::Menu(menu))
        }
        _ => Ok(LuaPopup::None),
    }
}
