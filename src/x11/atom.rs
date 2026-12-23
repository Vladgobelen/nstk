//! Интернирование X11-атомов.

use x11rb::protocol::xproto::ConnectionExt;
use x11rb::rust_connection::RustConnection;

#[derive(Debug, Clone, Copy)]
pub struct Atoms {
    pub wm_name: u32,
    pub wm_class: u32,
    pub net_wm_name: u32,
    pub net_wm_pid: u32,
    pub net_wm_window_type: u32,
    pub net_wm_strut_partial: u32,
    pub net_wm_state: u32,
    pub net_wm_state_hidden: u32,
    pub wm_change_state: u32,
    pub wm_normal_hints: u32,
    pub wm_size_hints: u32,
    pub net_utf8_string: u32,
}

impl Atoms {
    pub fn intern(conn: &RustConnection) -> Result<Self, Box<dyn std::error::Error>> {
        let i = |name: &[u8]| -> Result<u32, Box<dyn std::error::Error>> {
            Ok(conn.intern_atom(false, name)?.reply()?.atom)
        };
        Ok(Self {
            wm_name: i(b"WM_NAME")?,
            wm_class: i(b"WM_CLASS")?,
            net_wm_name: i(b"_NET_WM_NAME")?,
            net_wm_pid: i(b"_NET_WM_PID")?,
            net_wm_window_type: i(b"_NET_WM_WINDOW_TYPE")?,
            net_wm_strut_partial: i(b"_NET_WM_STRUT_PARTIAL")?,
            net_wm_state: i(b"_NET_WM_STATE")?,
            net_wm_state_hidden: i(b"_NET_WM_STATE_HIDDEN")?,
            wm_change_state: i(b"WM_CHANGE_STATE")?,
            wm_normal_hints: i(b"WM_NORMAL_HINTS")?,
            wm_size_hints: i(b"WM_SIZE_HINTS")?,
            net_utf8_string: i(b"UTF8_STRING")?,
        })
    }
}