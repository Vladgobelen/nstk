//! `field { ... }` — единое преобразование Lua-таблицы в дерево `Field`.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use mlua::{Function, Lua, Table};

use crate::field::{Anchor, Field, Invalidate, TextAnchor};
use crate::geometry::Rect;
use crate::img::Filter;

use super::color::read_color;
use super::input::build_input;
use super::slider::build_slider;

#[derive(Default)]
pub struct BuildContext {
    pub origin: (i32, i32),
    pub parent_size: Option<(i32, i32)>,
    pub state: Option<Table>,
    pub use_anchor: bool,
    pub cursor_zones: Vec<(Rect, String)>,
}

pub fn install(lua: &Lua, globals: &Table) -> mlua::Result<()> {
    let f = lua.create_function(|_, t: Table| {
        t.set("__field", true)?;
        Ok(t)
    })?;
    globals.set("field", f)?;
    Ok(())
}

fn apply_border_radius(t: &Table, field: &mut Field) {
    if let Ok(rt) = t.get::<Table>("border_radius") {
        let tl: i32 = rt.get("tl").unwrap_or(0);
        let tr: i32 = rt.get("tr").unwrap_or(0);
        let br: i32 = rt.get("br").unwrap_or(0);
        let bl: i32 = rt.get("bl").unwrap_or(0);
        field.set_border_radius_each(tl.max(0), tr.max(0), br.max(0), bl.max(0));
    } else if let Ok(r) = t.get::<i32>("border_radius") {
        field.set_border_radius(r);
    } else if let Ok(r) = t.get::<i32>("radius") {
        field.set_border_radius(r);
    }
}

pub fn build_field(t: &Table, ctx: &mut BuildContext) -> Field {
    let mut f = Field::new(0, 0, 1, 1);
    apply_table_to_field(t, &mut f, ctx);
    f
}

pub fn apply_table_to_field(t: &Table, field: &mut Field, ctx: &mut BuildContext) {
    if let Ok(Some(v)) = t.get::<Option<bool>>("visible") {
        field.set_visible(v);
    }
    if let Ok(Some(c)) = t.get::<Option<bool>>("closes_popup") {
        field.set_closes_popup(c);
    }
    if let Ok(layer) = t.get::<i32>("layer") {
        field.set_layer(layer.clamp(0, 255) as u8);
    }
    if let Ok(alpha) = t.get::<f32>("alpha") {
        field.set_alpha(alpha);
    }
    if let Ok(Some(iso)) = t.get::<Option<bool>>("alpha_isolate") {
        field.set_alpha_isolate(iso);
    }
    if let Ok(Some(v)) = t.get::<Option<bool>>("clamp_to_screen") {
        field.set_clamp_to_screen(v);
    }

    if let Some(bg) = read_color(t, "bg") {
        field.set_bg(Some(bg));
    } else if t.get::<bool>("bg").is_ok() {
        field.set_bg(None);
    }
    if let Some(bg) = read_color(t, "bg_hover") {
        field.set_bg_hover(Some(bg));
    }
    if let Some(bg) = read_color(t, "bg_pressed") {
        field.set_bg_pressed(Some(bg));
    }

    if let Some(border) = read_color(t, "border").or_else(|| read_color(t, "border_color")) {
        field.set_border(Some(border));
    }
    if let Ok(bw) = t.get::<i32>("border_width") {
        field.set_border_width(bw);
    }
    apply_border_radius(t, field);
    if let Some(bh) = read_color(t, "border_hover") {
        field.set_border_hover(Some(bh));
    }
    if let Some(bp) = read_color(t, "border_pressed") {
        field.set_border_pressed(Some(bp));
    }

    if let Ok(text) = t.get::<String>("text") {
        field.set_text(text);
        if let Ok(anchor) = t.get::<String>("text_anchor") {
            let pad: i32 = t.get("text_padding").unwrap_or(4);
            let a = match anchor.as_str() {
                "topleft" => TextAnchor::TopLeft { padding: pad },
                "centertop" => TextAnchor::CenterTop { padding: pad },
                "centerbottom" => TextAnchor::CenterBottom { padding: pad },
                "center" => TextAnchor::Center { padding: pad },
                _ => TextAnchor::TopLeft { padding: pad },
            };
            field.set_text_anchor(a);
        } else if let Ok(pad) = t.get::<i32>("text_padding") {
            field.set_text_anchor(TextAnchor::TopLeft { padding: pad });
        }
        if let Ok(size) = t.get::<f32>("text_size") {
            field.set_text_size(size);
        }
        if let Some(color) = read_color(t, "text_color") {
            field.set_text_color(color);
        }
        if let Ok(fit) = t.get::<bool>("text_fit") {
            if fit {
                let pad: i32 = t.get("text_fit_padding").unwrap_or(2);
                field.set_text_fit(pad);
            }
        }
        if let Ok(one_line) = t.get::<bool>("text_one_line") {
            field.set_text_one_line(one_line);
        } else if ctx.parent_size.is_some() {
            field.set_text_one_line(true);
        }
    } else if t.get::<bool>("text").is_ok() {
        field.clear_text();
    }

    if let Ok(img_t) = t.get::<Table>("image") {
        let iw: i32 = img_t.get("w").unwrap_or(0);
        let ih: i32 = img_t.get("h").unwrap_or(0);
        if iw > 0 && ih > 0 {
            if let Ok(pixels_t) = img_t.get::<Table>("pixels") {
                let pixels: Vec<u32> = pixels_t.sequence_values::<u32>().flatten().collect();
                if pixels.len() >= (iw * ih) as usize {
                    field.set_image(iw, ih, pixels);
                }
            }
        }
    } else if let Ok(img_path) = t.get::<String>("image") {
        if !img_path.is_empty() {
            let w_hint = t.get::<i32>("w").unwrap_or(16);
            let h_hint = t.get::<i32>("h").unwrap_or(16);
            let sz = t
                .get::<u32>("image_size")
                .unwrap_or_else(|_| w_hint.min(h_hint).max(16) as u32);
            if let Some(pixels) =
                crate::img::global().load(Path::new(&img_path), sz, Filter::Bilinear)
            {
                field.set_image(sz as i32, sz as i32, pixels);
            }
        }
    }

    let x = t.get::<i32>("x").unwrap_or(field.x);
    let y = t.get::<i32>("y").unwrap_or(field.y);
    let (def_w, def_h) = ctx.parent_size.unwrap_or((field.w, field.h));
    let w = t.get::<i32>("w").unwrap_or(def_w).max(1);
    let h = t.get::<i32>("h").unwrap_or(def_h).max(1);

    let abs_x = ctx.origin.0 + x;
    let abs_y = ctx.origin.1 + y;

    if let Ok(cursor) = t.get::<String>("cursor") {
        if !cursor.is_empty() {
            ctx.cursor_zones.push((Rect::new(abs_x, abs_y, w, h), cursor));
        }
    }

    field.set_size(w, h);
    if ctx.use_anchor {
        field.set_anchor(Anchor::TOP_LEFT);
        field.set_offset_px(x, y);
    } else {
        field.set_position(x, y);
    }

    let on_press = t.get::<Function>("on_press").ok();
    let on_click = t.get::<Function>("on_click").ok();
    let on_right_click = t.get::<Function>("on_right_click").ok();

    if on_press.is_some() || on_click.is_some() || on_right_click.is_some() {
        let left_fn = on_press.or(on_click).map(|f| Rc::new(RefCell::new(f)));
        let right_fn = on_right_click.map(|f| Rc::new(RefCell::new(f)));
        let state_opt = ctx.state.clone();

        field.set_on_click(move |_f, lx, ly, button| {
            let target = if button == 3 {
                right_fn.as_ref()
            } else {
                left_fn.as_ref()
            };
            if let Some(cb) = target {
                let res = if let Some(ref st) = state_opt {
                    cb.borrow().call::<()>((st, lx, ly, button))
                } else {
                    cb.borrow().call::<()>((lx, ly, button))
                };
                if let Err(e) = res {
                    eprintln!("[nstk][lua] on_click error: {e}");
                }
            }
        });
    }

    if let Ok(children_t) = t.get::<Table>("children") {
        let prev_origin = ctx.origin;
        let prev_parent_size = ctx.parent_size;
        ctx.origin = (abs_x, abs_y);
        if ctx.parent_size.is_some() {
            ctx.parent_size = Some((w, h));
        }
        apply_children(children_t, field, ctx);
        ctx.origin = prev_origin;
        ctx.parent_size = prev_parent_size;
    }
}

fn build_child_item(child_t: &Table, ctx: &mut BuildContext) -> Field {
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

fn apply_children(children_t: Table, field: &mut Field, ctx: &mut BuildContext) {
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
        ..Default::default()
    };
    apply_children(children_t, popup, &mut ctx);
}
