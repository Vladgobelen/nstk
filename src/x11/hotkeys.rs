//! Глобальные горячие клавиши X11 (`XGrabKey` / `XUngrabKey` / сопоставление событий).

use std::collections::HashMap;
use std::hash::Hash;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, GrabMode, ModMask, Window};
use x11rb::rust_connection::RustConnection;

use super::keyboard::{is_safe_hotkey, normalize_mods};
use super::keysym::{find_keycode_for_keysym, keysym_to_name, name_to_keysym};

fn extra_mods() -> [u16; 4] {
    [
        0,
        u16::from(ModMask::M2),
        u16::from(ModMask::LOCK),
        u16::from(ModMask::M2 | ModMask::LOCK),
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GrabbedEntry<K> {
    owner: K,
    keycode: u8,
    mods: u16,
    action: String,
}

pub struct Hotkeys<K> {
    entries: Vec<GrabbedEntry<K>>,
}

impl<K> Default for Hotkeys<K> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<K: Eq + Hash + Clone> Hotkeys<K> {
    pub fn clear(&mut self, conn: &RustConnection, root: Window) {
        if self.entries.is_empty() {
            return;
        }
        let extras = extra_mods();
        for e in self.entries.drain(..) {
            for &extra in &extras {
                let _ = conn.ungrab_key(e.keycode, root, ModMask::from(e.mods | extra));
            }
        }
        let _ = conn.flush();
    }

    pub fn unbind_owner(&mut self, conn: &RustConnection, root: Window, owner: &K) {
        let extras = extra_mods();
        self.entries.retain(|e| {
            if &e.owner == owner {
                for &extra in &extras {
                    let _ = conn.ungrab_key(e.keycode, root, ModMask::from(e.mods | extra));
                }
                false
            } else {
                true
            }
        });
        let _ = conn.flush();
    }

    pub fn bind_owner(
        &mut self,
        conn: &RustConnection,
        root: Window,
        owner: K,
        bindings: &HashMap<String, String>,
    ) {
        self.unbind_owner(conn, root, &owner);
        let extras = extra_mods();
        for (action, combo) in bindings {
            let Some((keycode, mods)) = parse_combo_to_x11(conn, combo) else {
                eprintln!("[nstk][hotkeys] ignored unsafe/unknown combo '{}' for '{}'", combo, action);
                continue;
            };

            let mut grabbed_ok = false;
            for &extra in &extras {
                if let Ok(cookie) = conn.grab_key(
                    false,
                    root,
                    ModMask::from(mods | extra),
                    keycode,
                    GrabMode::ASYNC,
                    GrabMode::ASYNC,
                ) {
                    if cookie.check().is_ok() {
                        grabbed_ok = true;
                    }
                }
            }

            if !grabbed_ok {
                eprintln!(
                    "[nstk][hotkeys] conflict: combo '{}' (keycode={}) already grabbed",
                    combo, keycode
                );
                continue;
            }

            self.entries.push(GrabbedEntry {
                owner: owner.clone(),
                keycode,
                mods,
                action: action.clone(),
            });
        }
        let _ = conn.flush();
    }

    pub fn match_event(&self, keycode: u8, state: u16) -> Option<(K, String)> {
        let clean = normalize_mods(state);
        for e in &self.entries {
            if e.keycode == keycode && e.mods == clean {
                return Some((e.owner.clone(), e.action.clone()));
            }
        }
        None
    }
}

pub fn parse_combo_to_x11(conn: &RustConnection, combo: &str) -> Option<(u8, u16)> {
    let mut mods: u16 = 0;
    let mut key_part: Option<&str> = None;

    for raw_tok in combo.split('+') {
        let tok = raw_tok.trim();
        if tok.is_empty() {
            continue;
        }
        match tok.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => mods |= u16::from(ModMask::CONTROL),
            "alt" | "mod1" => mods |= u16::from(ModMask::M1),
            "shift" => mods |= u16::from(ModMask::SHIFT),
            "super" | "win" | "mod4" => mods |= u16::from(ModMask::M4),
            _ => key_part = Some(tok),
        }
    }

    let key_str = key_part?;
    let keysym = name_to_keysym(key_str)?;
    let canon_name = keysym_to_name(keysym)?;
    if !is_safe_hotkey(mods, &canon_name) {
        return None;
    }
    let keycode = find_keycode_for_keysym(conn, keysym)?;
    Some((keycode, mods))
}
