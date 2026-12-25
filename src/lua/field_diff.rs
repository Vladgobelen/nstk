//! Дифф-синхронизация дочерних элементов `Field` из Lua-таблиц (`apply_children`, `sync_popup_from_table`).

use mlua::Table;

use crate::field::{Field, Invalidate};

use super::field::{apply_table_to_field, build_field, BuildContext};
use super::input::build_input;
use super::slider::build_slider;

pub fn build_child_item(child_t: &Table, ctx: &mut BuildContext) -> Field {
    if child_t.get::<bool>("__slider").unwrap_or(false) {
        let init_v = child_t.get::<f64>("value").unwrap_or(0.0);
        let _ = child_t.set("_synced_value", init_v);
        if let Some(s) = build_slider(child_t) {
            return s.into_field();
        }
    }
    if child_t.get::<bool>("__input").unwrap_or(false) {
        return build_input(child_t).into_field();
    }
    build_field(child_t, ctx)
}

pub fn apply_children(children_t: Table, field: &mut Field, ctx: &mut BuildContext) {
    let n = children_t.raw_len();
    let existing = field.child_count();
    let common = n.min(existing);

    for i in 0..common {
        let Ok(child_t) = children_t.get::<Table>(i + 1) else {
            continue;
        };
        if child_t.get::<bool>("__input").unwrap_or(false) {
            continue;
        }
        if child_t.get::<bool>("__slider").unwrap_or(false) {
            if let Some(child) = field.child_mut(i) {
                let cur_v = child_t.get::<f64>("value").unwrap_or(0.0);
                let prev_v = child_t.get::<f64>("_synced_value").unwrap_or(f64::NAN);
                if !child.is_pressed() && (cur_v - prev_v).abs() > f64::EPSILON {
                    let _ = child_t.set("_synced_value", cur_v);
                    if let Some(s) = build_slider(&child_t) {
                        *child = s.into_field();
                    }
                }
            }
            continue;
        }
        if let Some(child) = field.child_mut(i) {
            apply_table_to_field(&child_t, child, ctx);
        }
    }

    if n > existing {
        for i in existing..n {
            let Ok(child_t) = children_t.get::<Table>(i + 1) else {
                continue;
            };
            field.add_child(build_child_item(&child_t, ctx));
        }
        field.invalidate(Invalidate::Recursive);
    }

    if n < existing {
        for _ in n..existing {
            field.remove_child(n);
        }
        field.invalidate(Invalidate::Recursive);
    }
}

pub fn sync_popup_from_table(t: &Table, popup: &mut Field, state: Option<&Table>) {
    if let (Ok(w), Ok(h)) = (t.get::<i32>("w"), t.get::<i32>("h")) {
        if w > 0 && h > 0 && (popup.w != w || popup.h != h) {
            popup.set_size(w, h);
        }
    }
    let Ok(children_t) = t.get::<Table>("children") else {
        return;
    };
    let mut ctx = BuildContext {
        state: state.cloned(),
        update_existing: true,
        ..Default::default()
    };
    apply_children(children_t, popup, &mut ctx);
}
