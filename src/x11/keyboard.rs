//! Декодирование X11 `KeyPressEvent` в `KeyEvent` и форматирование комбинаций клавиш.

use x11rb::protocol::xproto::{KeyPressEvent, ModMask};
use x11rb::rust_connection::RustConnection;

use super::keysym::keycode_to_name;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    Char(char),
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Backspace,
    Delete,
    Enter,
    Escape,
    Tab,
    Unknown,
}

pub fn decode_key_event(e: &KeyPressEvent) -> KeyEvent {
    keycode_to_key_event(e.detail, u16::from(e.state))
}

pub fn decode_key_press(e: &KeyPressEvent) -> char {
    match decode_key_event(e) {
        KeyEvent::Char(c) => c,
        KeyEvent::Enter => '\r',
        KeyEvent::Backspace => '\x08',
        KeyEvent::Escape => '\x1b',
        KeyEvent::Tab => '\t',
        _ => '\0',
    }
}

pub fn keycode_to_key_event(keycode: u8, state: u16) -> KeyEvent {
    match keycode {
        9 => return KeyEvent::Escape,
        22 => return KeyEvent::Backspace,
        23 => return KeyEvent::Tab,
        36 | 104 => return KeyEvent::Enter,
        65 => return KeyEvent::Char(' '),
        110 => return KeyEvent::Home,
        111 => return KeyEvent::Up,
        113 => return KeyEvent::Left,
        114 => return KeyEvent::Right,
        115 => return KeyEvent::End,
        116 => return KeyEvent::Down,
        119 => return KeyEvent::Delete,
        _ => {}
    }

    let shift = (state & 1) != 0;
    let c = match keycode {
        10 => if shift { '!' } else { '1' },
        11 => if shift { '@' } else { '2' },
        12 => if shift { '#' } else { '3' },
        13 => if shift { '$' } else { '4' },
        14 => if shift { '%' } else { '5' },
        15 => if shift { '^' } else { '6' },
        16 => if shift { '&' } else { '7' },
        17 => if shift { '*' } else { '8' },
        18 => if shift { '(' } else { '9' },
        19 => if shift { ')' } else { '0' },
        20 => if shift { '_' } else { '-' },
        21 => if shift { '+' } else { '=' },
        24 => 'q', 25 => 'w', 26 => 'e', 27 => 'r', 28 => 't',
        29 => 'y', 30 => 'u', 31 => 'i', 32 => 'o', 33 => 'p',
        34 => if shift { '{' } else { '[' },
        35 => if shift { '}' } else { ']' },
        38 => 'a', 39 => 's', 40 => 'd', 41 => 'f', 42 => 'g',
        43 => 'h', 44 => 'j', 45 => 'k', 46 => 'l',
        47 => if shift { ':' } else { ';' },
        48 => if shift { '"' } else { '\'' },
        51 => if shift { '|' } else { '\\' },
        52 => 'z', 53 => 'x', 54 => 'c', 55 => 'v', 56 => 'b',
        57 => 'n', 58 => 'm',
        59 => if shift { '<' } else { ',' },
        60 => if shift { '>' } else { '.' },
        61 => if shift { '?' } else { '/' },
        _ => return KeyEvent::Unknown,
    };

    let ch = if shift && c.is_ascii_lowercase() {
        c.to_ascii_uppercase()
    } else {
        c
    };
    KeyEvent::Char(ch)
}

pub fn normalize_mods(state: u16) -> u16 {
    let allowed = u16::from(ModMask::SHIFT | ModMask::CONTROL | ModMask::M1 | ModMask::M4);
    state & allowed
}

pub fn is_safe_hotkey(mods: u16, key_name: &str) -> bool {
    if mods != 0 {
        return true;
    }
    key_name.starts_with("XF86")
}

pub fn format_key_combo(conn: &RustConnection, keycode: u8, state: u16) -> Option<String> {
    let mods = normalize_mods(state);
    let key_name = keycode_to_name(conn, keycode)?;
    if !is_safe_hotkey(mods, &key_name) {
        return None;
    }
    let mut parts = Vec::new();
    if (mods & u16::from(ModMask::CONTROL)) != 0 {
        parts.push("Ctrl".to_string());
    }
    if (mods & u16::from(ModMask::M1)) != 0 {
        parts.push("Alt".to_string());
    }
    if (mods & u16::from(ModMask::M4)) != 0 {
        parts.push("Super".to_string());
    }
    if (mods & u16::from(ModMask::SHIFT)) != 0 {
        parts.push("Shift".to_string());
    }
    parts.push(key_name);
    Some(parts.join("+"))
}
