//! `slider { ... }` — декларативный бегунок `Slider` из Lua.

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{Function, Lua, Table};

use crate::color::Color;
use crate::slider::{Orientation, Slider, SliderStyle};

use super::color::read_color;

pub fn install(lua: &Lua, globals: &Table) -> mlua::Result<()> {
    let f = lua.create_function(|_, t: Table| {
        t.set("__slider", true)?;
        Ok(t)
    })?;
    globals.set("slider", f)?;
    Ok(())
}

pub fn build_slider(t: &Table) -> Option<Slider> {
    let x: i32 = t.get("x").unwrap_or(0);
    let y: i32 = t.get("y").unwrap_or(0);
    let w: i32 = t.get("w").unwrap_or(28);
    let h: i32 = t.get("h").unwrap_or(120);
    let min: f64 = t.get("min").unwrap_or(0.0);
    let max: f64 = t.get("max").unwrap_or(100.0);
    if max <= min {
        return None;
    }
    let value: f64 = t.get("value").unwrap_or(min);
    let step: f64 = t.get("step").unwrap_or(1.0);
    let orient_s: String = t
        .get("orientation")
        .unwrap_or_else(|_| "vertical".into());
    let orientation = if orient_s == "horizontal" {
        Orientation::Horizontal
    } else {
        Orientation::Vertical
    };

    let fill = read_color(t, "fill").unwrap_or_else(|| Color::rgb(0x80, 0x80, 0x80));

    let mut slider = Slider::new(
        x,
        y,
        w,
        h,
        min,
        max,
        value,
        step,
        orientation,
        SliderStyle {
            fill,
            ..Default::default()
        },
    );

    if let Ok(cb) = t.get::<Function>("on_change") {
        let cb = Rc::new(RefCell::new(cb));
        slider.set_on_change(move |v| {
            let _ = cb.borrow().call::<()>(v);
        });
    }

    if let Ok(cb) = t.get::<Function>("on_release") {
        let cb = Rc::new(RefCell::new(cb));
        slider.set_on_release(move |v| {
            let _ = cb.borrow().call::<()>(v);
        });
    }

    Some(slider)
}
