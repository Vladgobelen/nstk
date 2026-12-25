//! Преобразование X11 `Keysym` ↔ строковое имя клавиши и поиск `keycode`.

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, Keysym};
use x11rb::rust_connection::RustConnection;

const NAMED_KEYSYMS: &[(Keysym, &str, &[&str])] = &[
    (0x1008_FF02, "XF86MonBrightnessUp", &["brightnessup"]),
    (0x1008_FF03, "XF86MonBrightnessDown", &["brightnessdown"]),
    (0x1008_FF13, "XF86AudioRaiseVolume", &[]),
    (0x1008_FF11, "XF86AudioLowerVolume", &[]),
    (0x1008_FF12, "XF86AudioMute", &[]),
    (0xFF52, "Up", &[]),
    (0xFF54, "Down", &[]),
    (0xFF51, "Left", &[]),
    (0xFF53, "Right", &[]),
    (0xFF50, "Home", &[]),
    (0xFF57, "End", &[]),
    (0xFF55, "PageUp", &["prior"]),
    (0xFF56, "PageDown", &["next"]),
    (0xFF63, "Insert", &[]),
    (0xFFFF, "Delete", &[]),
    (0x0020, "Space", &[]),
    (0xFF09, "Tab", &[]),
    (0xFF0D, "Enter", &["return"]),
    (0xFF1B, "Escape", &["esc"]),
    (0xFF08, "Backspace", &[]),
    (0x003D, "=", &["plus", "equal"]),
    (0x002D, "-", &["minus"]),
    (0x002F, "/", &["slash"]),
    (0x005C, "\\", &["backslash"]),
    (0x002C, ",", &["comma"]),
    (0x002E, ".", &["period"]),
    (0x003B, ";", &["semicolon"]),
    (0x0027, "'", &["apostrophe"]),
    (0x005B, "[", &["bracketleft"]),
    (0x005D, "]", &["bracketright"]),
    (0x0060, "`", &["grave"]),
];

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
    if let Some((_, canon, _)) = NAMED_KEYSYMS.iter().find(|(s, _, _)| *s == sym) {
        if sym == 0xFF1B || sym == 0xFF08 {
            return None;
        }
        return Some((*canon).to_string());
    }
    match sym {
        0xFFBE..=0xFFC9 => Some(format!("F{}", sym - 0xFFBE + 1)),
        0x0030..=0x0039 | 0x0061..=0x007A => {
            Some(char::from_u32(sym)?.to_ascii_uppercase().to_string())
        }
        0x0041..=0x005A => Some(char::from_u32(sym)?.to_string()),
        _ => None,
    }
}

pub fn name_to_keysym(name: &str) -> Option<Keysym> {
    let low = name.to_ascii_lowercase();
    for &(sym, canon, aliases) in NAMED_KEYSYMS {
        if canon.eq_ignore_ascii_case(&low) || aliases.iter().any(|a| *a == low) {
            return Some(sym);
        }
    }
    if let Some(num_str) = low.strip_prefix('f') {
        if let Ok(n) = num_str.parse::<u32>() {
            if (1..=12).contains(&n) {
                return Some(0xFFBE + n - 1);
            }
        }
    }
    let mut chars = low.chars();
    let ch = chars.next()?;
    if chars.next().is_none() && ch.is_ascii_alphanumeric() {
        Some(ch as u32)
    } else {
        None
    }
}
