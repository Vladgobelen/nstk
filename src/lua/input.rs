//! `input { ... }` — декларативное поле ввода `TextInput` из Lua.

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{Function, Lua, Table};

use crate::text_input::{TextInput, TextInputStyle};

pub fn install(lua: &Lua, globals: &Table) -> mlua::Result<()> {
    let f = lua.create_function(|_, t: Table| {
        t.set("__input", true)?;
        Ok(t)
    })?;
    globals.set("input", f)?;
    Ok(())
}

pub fn build_input(t: &Table) -> TextInput {
    let x: i32 = t.get("x").unwrap_or(10);
    let y: i32 = t.get("y").unwrap_or(10);
    let w: i32 = t.get("w").unwrap_or(280);
    let h: i32 = t.get("h").unwrap_or(28);
    let value: String = t.get("value").unwrap_or_default();
    let placeholder: String = t.get("placeholder").unwrap_or_default();

    let mut input = TextInput::new(x, y, w, h, value, placeholder, TextInputStyle::default());

    if let Ok(f) = t.get::<Function>("on_change") {
        let cb = Rc::new(RefCell::new(f));
        input.set_on_change(move |txt| {
            let _ = cb.borrow().call::<()>(txt);
        });
    }

    if let Ok(f) = t.get::<Function>("on_submit") {
        let cb = Rc::new(RefCell::new(f));
        input.set_on_submit(move |txt| {
            let _ = cb.borrow().call::<()>(txt);
        });
    }

    input
}
