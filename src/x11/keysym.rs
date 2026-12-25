//! Преобразование X11 `Keysym` ↔ строковое имя клавиши и поиск `keycode`.

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, Keysym};
use x11rb::rust_connection::RustConnection;

pub fn keycode_to_name(conn: &RustConnection, keycode: u8) -> Option<String> {
    let setup = conn.setup();
    if keycode < setup.min_keycode || keycode > setup.max_keycode {
        return None;
    }
    let reply = conn.get_keyboard_mapping(keycode, 1).ok()?.reply().ok()?;
    for &sym in &reply.keysyms {
        if sym == 0 {
            continue;
        }
        if matches!(sym, 0xFFE1..=0xFFEE | 0xFE03 | 0xFE11) {
            return None;
        }
        if let Some(name) = keysym_to_name(sym) {
            return Some(name);
        }
    }
    None
}

pub fn find_keycode_for_keysym(conn: &RustConnection, target: Keysym) -> Option<u8> {
    let setup = conn.setup();
    let min_kc = setup.min_keycode;
    let max_kc = setup.max_keycode;
    if max_kc < min_kc {
        return None;
    }
    let reply = conn
        .get_keyboard_mapping(min_kc, max_kc - min_kc + 1)
        .ok()?
        .reply()
        .ok()?;
    let syms_per_kc = reply.keysyms_per_keycode as usize;
    if syms_per_kc == 0 {
        return None;
    }
    for (idx, chunk) in reply.keysyms.chunks(syms_per_kc).enumerate() {
        if chunk.contains(&target) {
            return Some(min_kc + idx as u8);
        }
    }
    None
}

pub fn keysym_to_name(sym: Keysym) -> Option<String> {
    let s = match sym {
        0x1008_FF02 => "XF86MonBrightnessUp".to_string(),
        0x1008_FF03 => "XF86MonBrightnessDown".to_string(),
        0x1008_FF13 => "XF86AudioRaiseVolume".to_string(),
        0x1008_FF11 => "XF86AudioLowerVolume".to_string(),
        0x1008_FF12 => "XF86AudioMute".to_string(),
        0xFF52 => "Up".to_string(),
        0xFF54 => "Down".to_string(),
        0xFF51 => "Left".to_string(),
        0xFF53 => "Right".to_string(),
        0xFF50 => "Home".to_string(),
        0xFF57 => "End".to_string(),
        0xFF55 => "PageUp".to_string(),
        0xFF56 => "PageDown".to_string(),
        0xFF63 => "Insert".to_string(),
        0xFFFF => "Delete".to_string(),
        0x0020 => "Space".to_string(),
        0xFF09 => "Tab".to_string(),
        0xFF0D => "Enter".to_string(),
        0x003D => "=".to_string(),
        0x002D => "-".to_string(),
        0x002F => "/".to_string(),
        0x005C => "\\".to_string(),
        0x002C => ",".to_string(),
        0x002E => ".".to_string(),
        0x003B => ";".to_string(),
        0x0027 => "'".to_string(),
        0x005B => "[".to_string(),
        0x005D => "]".to_string(),
        0x0060 => "`".to_string(),
        0xFFBE..=0xFFC9 => format!("F{}", sym - 0xFFBE + 1),
        0x0030..=0x0039 | 0x0061..=0x007A => {
            char::from_u32(sym)?.to_ascii_uppercase().to_string()
        }
        0x0041..=0x005A => char::from_u32(sym)?.to_string(),
        _ => return None,
    };
    Some(s)
}

pub fn name_to_keysym(name: &str) -> Option<Keysym> {
    let low = name.to_ascii_lowercase();
    let sym = match low.as_str() {
        "xf86monbrightnessup" | "brightnessup" => 0x1008_FF02,
        "xf86monbrightnessdown" | "brightnessdown" => 0x1008_FF03,
        "xf86audioraisevolume" => 0x1008_FF13,
        "xf86audiolowervolume" => 0x1008_FF11,
        "xf86audiomute" => 0x1008_FF12,
        "up" => 0xFF52,
        "down" => 0xFF54,
        "left" => 0xFF51,
        "right" => 0xFF53,
        "home" => 0xFF50,
        "end" => 0xFF57,
        "pageup" | "prior" => 0xFF55,
        "pagedown" | "next" => 0xFF56,
        "insert" => 0xFF63,
        "delete" => 0xFFFF,
        "space" => 0x0020,
        "tab" => 0xFF09,
        "return" | "enter" => 0xFF0D,
        "escape" | "esc" => 0xFF1B,
        "backspace" => 0xFF08,
        "plus" | "equal" | "=" => 0x003D,
        "minus" | "-" => 0x002D,
        "slash" | "/" => 0x002F,
        "backslash" | "\\" => 0x005C,
        "comma" | "," => 0x002C,
        "period" | "." => 0x002E,
        "semicolon" | ";" => 0x003B,
        "apostrophe" | "'" => 0x0027,
        "bracketleft" | "[" => 0x005B,
        "bracketright" | "]" => 0x005D,
        "grave" | "`" => 0x0060,
        "f1" => 0xFFBE,
        "f2" => 0xFFBF,
        "f3" => 0xFFC0,
        "f4" => 0xFFC1,
        "f5" => 0xFFC2,
        "f6" => 0xFFC3,
        "f7" => 0xFFC4,
        "f8" => 0xFFC5,
        "f9" => 0xFFC6,
        "f10" => 0xFFC7,
        "f11" => 0xFFC8,
        "f12" => 0xFFC9,
        _ => {
            let mut chars = low.chars();
            let ch = chars.next()?;
            if chars.next().is_none() && ch.is_ascii_alphanumeric() {
                ch as u32
            } else {
                return None;
            }
        }
    };
    Some(sym)
}
