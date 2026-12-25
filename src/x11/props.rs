//! Единые хелперы чтения X11-свойств окон (`u32`, `Vec<u32>`, `String`, `WM_CLASS`, `ATOM`).

use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, Window};
use x11rb::rust_connection::RustConnection;

pub fn get_u32(conn: &RustConnection, win: Window, atom: u32) -> Option<u32> {
    let r = conn
        .get_property(false, win, atom, AtomEnum::ANY, 0, 1)
        .ok()?
        .reply()
        .ok()?;
    if r.value_len == 0 || r.value.len() < 4 {
        return None;
    }
    Some(u32::from_ne_bytes([
        r.value[0], r.value[1], r.value[2], r.value[3],
    ]))
}

pub fn get_u32_vec(conn: &RustConnection, win: Window, atom: u32, max_len: u32) -> Vec<u32> {
    let r = conn
        .get_property(false, win, atom, AtomEnum::ANY, 0, max_len)
        .ok()
        .and_then(|c| c.reply().ok());
    if let Some(r) = r {
        r.value32().map(|it| it.collect()).unwrap_or_default()
    } else {
        Vec::new()
    }
}

pub fn get_string(conn: &RustConnection, win: Window, atom: u32) -> Option<String> {
    let r = conn
        .get_property(false, win, atom, AtomEnum::ANY, 0, 1024)
        .ok()?
        .reply()
        .ok()?;
    if r.value_len == 0 {
        return None;
    }
    let s = String::from_utf8_lossy(&r.value)
        .trim_matches('\0')
        .trim()
        .to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

pub fn get_wm_class(conn: &RustConnection, win: Window, wm_class_atom: u32) -> (String, String) {
    let r = conn
        .get_property(false, win, wm_class_atom, AtomEnum::STRING, 0, 64)
        .ok()
        .and_then(|c| c.reply().ok());
    if let Some(r) = r {
        if r.value_len > 0 {
            let parts: Vec<String> = r
                .value
                .split(|&b| b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s).to_string())
                .collect();
            let instance = parts.first().cloned().unwrap_or_default();
            let class = parts.get(1).cloned().unwrap_or_default();
            return (instance, class);
        }
    }
    (String::new(), String::new())
}

pub fn get_atoms(conn: &RustConnection, win: Window, atom: u32) -> Vec<u32> {
    let r = conn
        .get_property(false, win, atom, AtomEnum::ATOM, 0, 32)
        .ok()
        .and_then(|c| c.reply().ok());
    if let Some(r) = r {
        r.value32().map(|it| it.collect()).unwrap_or_default()
    } else {
        Vec::new()
    }
}
