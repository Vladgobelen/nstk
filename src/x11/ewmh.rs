//! Операции управления X11-окнами (ICCCM / EWMH): активация, закрытие, сворачивание, `_NET_WM_STATE`.

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    AtomEnum, ClientMessageData, ClientMessageEvent, ConnectionExt as _, EventMask, InputFocus,
    PropMode, Window,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::atom::Atoms;
use super::props::get_atoms;

pub fn activate_window(conn: &RustConnection, root: Window, atoms: &Atoms, win: Window) {
    let ev = ClientMessageEvent::new(
        32,
        win,
        atoms.net_active_window,
        ClientMessageData::from([1u32, x11rb::CURRENT_TIME, 0, 0, 0]),
    );
    let _ = conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        ev,
    );
    let _ = conn.flush();
}

pub fn focus_client(conn: &RustConnection, atoms: &Atoms, win: Window) {
    let _ = conn.set_input_focus(InputFocus::POINTER_ROOT, win, x11rb::CURRENT_TIME);
    let protocols = get_atoms(conn, win, atoms.wm_protocols);
    if protocols.contains(&atoms.wm_take_focus) {
        let ev = ClientMessageEvent::new(
            32,
            win,
            atoms.wm_protocols,
            ClientMessageData::from([atoms.wm_take_focus, x11rb::CURRENT_TIME, 0, 0, 0]),
        );
        let _ = conn.send_event(false, win, EventMask::NO_EVENT, ev);
    }
    let _ = conn.flush();
}

pub fn close_window(conn: &RustConnection, root: Window, atoms: &Atoms, win: Window) {
    let ev = ClientMessageEvent::new(
        32,
        win,
        atoms.net_close_window,
        ClientMessageData::from([1u32, x11rb::CURRENT_TIME, 0, 0, 0]),
    );
    let _ = conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        ev,
    );
    let _ = conn.flush();
}

pub fn close_client_direct(conn: &RustConnection, atoms: &Atoms, win: Window) {
    let protocols = get_atoms(conn, win, atoms.wm_protocols);
    if protocols.contains(&atoms.wm_delete_window) {
        let ev = ClientMessageEvent::new(
            32,
            win,
            atoms.wm_protocols,
            ClientMessageData::from([atoms.wm_delete_window, x11rb::CURRENT_TIME, 0, 0, 0]),
        );
        let _ = conn.send_event(false, win, EventMask::NO_EVENT, ev);
    } else {
        let _ = conn.kill_client(win);
    }
    let _ = conn.flush();
}

pub fn minimize_window(conn: &RustConnection, root: Window, atoms: &Atoms, win: Window) {
    let ev = ClientMessageEvent::new(
        32,
        win,
        atoms.wm_change_state,
        ClientMessageData::from([3u32, 0, 0, 0, 0]),
    );
    let _ = conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        ev,
    );
    let _ = conn.flush();
}

pub fn set_client_wm_state(conn: &RustConnection, atoms: &Atoms, win: Window, state: u32) {
    let _ = conn.change_property32(
        PropMode::REPLACE,
        win,
        atoms.wm_state,
        atoms.wm_state,
        &[state, x11rb::NONE],
    );
    let _ = conn.flush();
}

pub fn set_net_wm_state_atom(
    conn: &RustConnection,
    root: Window,
    atoms: &Atoms,
    win: Window,
    state_atom: u32,
    enabled: bool,
) {
    let mut states = get_atoms(conn, win, atoms.net_wm_state);
    if enabled {
        if !states.contains(&state_atom) {
            states.push(state_atom);
        }
    } else {
        states.retain(|&a| a != state_atom);
    }
    let _ = conn.change_property32(
        PropMode::REPLACE,
        win,
        atoms.net_wm_state,
        AtomEnum::ATOM,
        &states,
    );

    let action = if enabled { 1u32 } else { 0u32 };
    let ev = ClientMessageEvent::new(
        32,
        win,
        atoms.net_wm_state,
        ClientMessageData::from([action, state_atom, 0, 1, 0]),
    );
    let _ = conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        ev,
    );
    let _ = conn.flush();
}
