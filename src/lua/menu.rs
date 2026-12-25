//! Сборка `PopupMenu` из Lua-таблицы (одна функциональность: разбор `items`, `submenu`, `shortcut`, `radius` и запуск `run:`).

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{Function, Table};

use crate::geometry::Rect;
use crate::popup_menu::{MenuActionKind, PopupMenu, PopupMenuItem, PopupStyle};
use crate::x11::X11Backend;

fn read_radius(
    t: &Table,
    key: &str,
    default: (i32, i32, i32, i32),
) -> (i32, i32, i32, i32) {
    if let Ok(rt) = t.get::<Table>(key) {
        let tl: i32 = rt.get("tl").unwrap_or(0);
        let tr: i32 = rt.get("tr").unwrap_or(0);
        let br: i32 = rt.get("br").unwrap_or(0);
        let bl: i32 = rt.get("bl").unwrap_or(0);
        (tl.max(0), tr.max(0), br.max(0), bl.max(0))
    } else {
        default
    }
}

fn build_menu_items(
    items_t: &Table,
    callbacks: &mut Vec<Rc<RefCell<Function>>>,
) -> Vec<PopupMenuItem> {
    let mut menu_items = Vec::new();
    for pair in items_t.clone().sequence_values::<Table>() {
        let Ok(item_t) = pair else { continue };
        let label: String = item_t.get("label").unwrap_or_default();
        let action: String = item_t.get("action").unwrap_or_default();

        if action == "separator" || item_t.get::<bool>("separator").unwrap_or(false) {
            menu_items.push(PopupMenuItem::separator());
            continue;
        }

        let mut item = if let Ok(sub_t) = item_t.get::<Table>("submenu") {
            let sub_items = build_menu_items(&sub_t, callbacks);
            PopupMenuItem::new(label, MenuActionKind::None).with_submenu(sub_items)
        } else if let Ok(cb) = item_t.get::<Function>("on_click") {
            let idx = callbacks.len();
            callbacks.push(Rc::new(RefCell::new(cb)));
            PopupMenuItem::new(label, MenuActionKind::Custom(format!("__lua_cb:{idx}")))
        } else if let Some(cmd) = action.strip_prefix("run:") {
            PopupMenuItem::new(label, MenuActionKind::Run(cmd.trim().to_string()))
        } else if !action.is_empty() {
            PopupMenuItem::new(label, MenuActionKind::Custom(action))
        } else {
            PopupMenuItem::new(label, MenuActionKind::None)
        };

        if let Ok(sc) = item_t.get::<String>("shortcut") {
            if !sc.is_empty() {
                item = item.with_shortcut(sc);
            }
        }

        menu_items.push(item);
    }
    menu_items
}

pub fn build_and_open_popup_menu<F>(
    x11: Rc<X11Backend>,
    t: &Table,
    root_x: i32,
    root_y: i32,
    base_style: PopupStyle,
    default_win_radius: (i32, i32, i32, i32),
    default_item_radius: (i32, i32, i32, i32),
    mut on_custom_action: F,
) -> Result<PopupMenu, Box<dyn std::error::Error>>
where
    F: FnMut(&str) + 'static,
{
    let items_t: Table = t
        .get("items")
        .map_err(|_| "popup_menu: missing 'items' table")?;

    let mut callbacks = Vec::new();
    let menu_items = build_menu_items(&items_t, &mut callbacks);
    if menu_items.is_empty() {
        return Err("popup_menu: empty items".into());
    }

    let style = PopupStyle {
        window_radius: read_radius(t, "window_radius", default_win_radius),
        item_radius: read_radius(t, "item_radius", default_item_radius),
        ..base_style
    };

    let mut menu = PopupMenu::new(menu_items)
        .with_style(style)
        .with_executor(move |act| match act {
            MenuActionKind::Run(cmd) => {
                if !cmd.is_empty() {
                    let _ = std::process::Command::new("sh")
                        .arg("-c")
                        .arg(format!("{cmd} >/dev/null 2>&1 &"))
                        .spawn();
                }
            }
            MenuActionKind::Custom(raw) => {
                if let Some(idx_str) = raw.strip_prefix("__lua_cb:") {
                    if let Ok(idx) = idx_str.parse::<usize>() {
                        if let Some(cb) = callbacks.get(idx) {
                            let _ = cb.borrow().call::<()>(());
                        }
                    }
                } else {
                    on_custom_action(raw);
                }
            }
            _ => {}
        });

    let (sw, sh) = x11.screen_size();
    let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);
    menu.open(x11, root_x, root_y, screen_rect)?;
    Ok(menu)
}
