//! Операции с X11-окном.

use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::xproto::ConnectionExt;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as WrapperConnectionExt;

use super::atom::Atoms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowType {
    Desktop, Dock, Toolbar, Menu, Utility, Splash,
    Dialog, DropdownMenu, PopupMenu, Tooltip,
    Notification, Combo, Dnd, Normal,
}

impl WindowType {
    pub fn atom_name(&self) -> &'static [u8] {
        match self {
            WindowType::Desktop => b"_NET_WM_WINDOW_TYPE_DESKTOP",
            WindowType::Dock => b"_NET_WM_WINDOW_TYPE_DOCK",
            WindowType::Toolbar => b"_NET_WM_WINDOW_TYPE_TOOLBAR",
            WindowType::Menu => b"_NET_WM_WINDOW_TYPE_MENU",
            WindowType::Utility => b"_NET_WM_WINDOW_TYPE_UTILITY",
            WindowType::Splash => b"_NET_WM_WINDOW_TYPE_SPLASH",
            WindowType::Dialog => b"_NET_WM_WINDOW_TYPE_DIALOG",
            WindowType::DropdownMenu => b"_NET_WM_WINDOW_TYPE_DROPDOWN_MENU",
            WindowType::PopupMenu => b"_NET_WM_WINDOW_TYPE_POPUP_MENU",
            WindowType::Tooltip => b"_NET_WM_WINDOW_TYPE_TOOLTIP",
            WindowType::Notification => b"_NET_WM_WINDOW_TYPE_NOTIFICATION",
            WindowType::Combo => b"_NET_WM_WINDOW_TYPE_COMBO",
            WindowType::Dnd => b"_NET_WM_WINDOW_TYPE_DND",
            WindowType::Normal => b"_NET_WM_WINDOW_TYPE_NORMAL",
        }
    }

    pub fn requires_override_redirect(&self) -> bool {
        matches!(
            self,
            WindowType::DropdownMenu | WindowType::PopupMenu | WindowType::Tooltip
            | WindowType::Notification | WindowType::Combo | WindowType::Dnd
        )
    }
}

pub struct X11Window {
    pub id: Window,
    pub gc: Gcontext,
    pub depth: u8,
    pub visual: Visualid,
    pub colormap: Colormap,
}

pub fn find_argb_visual(conn: &RustConnection, screen_num: usize) -> Option<(u8, Visualid)> {
    let setup = conn.setup();
    let screen = &setup.roots[screen_num];
    for depth in &screen.allowed_depths {
        if depth.depth == 32 {
            for visual in &depth.visuals {
                if visual.class == VisualClass::TRUE_COLOR {
                    return Some((depth.depth, visual.visual_id));
                }
            }
        }
    }
    None
}

pub fn create(
    conn: &RustConnection,
    root: Window,
    screen_num: usize,
    atoms: &Atoms,
    x: i32, y: i32, w: u16, h: u16,
    kind: WindowType,
    decorated: bool,
    override_redirect: bool,
    title: &str,
) -> Result<X11Window, Box<dyn std::error::Error>> {
    let id: Window = conn.generate_id()?;
    let gc: Gcontext = conn.generate_id()?;

    let (depth, visual, colormap) = if let Some((d, v)) = find_argb_visual(conn, screen_num) {
        let cmap = conn.generate_id()?;
        conn.create_colormap(ColormapAlloc::NONE, cmap, root, v)?;
        (d, v, cmap)
    } else {
        let screen = &conn.setup().roots[screen_num];
        (screen.root_depth, screen.root_visual, x11rb::NONE)
    };

    let mut aux = CreateWindowAux::new()
        .background_pixmap(x11rb::NONE)
        .border_pixel(0)
        .colormap(colormap)
        .event_mask(
            EventMask::EXPOSURE | EventMask::BUTTON_PRESS
                | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION
                | EventMask::ENTER_WINDOW | EventMask::LEAVE_WINDOW
                | EventMask::STRUCTURE_NOTIFY | EventMask::PROPERTY_CHANGE
                | EventMask::KEY_PRESS | EventMask::KEY_RELEASE
                | EventMask::FOCUS_CHANGE,
        );

    if override_redirect {
        aux = aux.override_redirect(1);
    }

    conn.create_window(
        depth, id, root,
        x as i16, y as i16, w, h, 0,
        WindowClass::INPUT_OUTPUT, visual,
        &aux,
    )?;
    conn.create_gc(gc, id, &CreateGCAux::new())?;

    let win = X11Window { id, gc, depth, visual, colormap };

    if !title.is_empty() {
        set_title(conn, &win, atoms, title)?;
    }

    let type_atom = conn.intern_atom(false, kind.atom_name())?.reply()?.atom;
    conn.change_property32(
        PropMode::REPLACE, id, atoms.net_wm_window_type,
        AtomEnum::ATOM, &[type_atom],
    )?;

    if !override_redirect && !kind.requires_override_redirect() {
        let hints: [u32; 5] = [1, x as u32, y as u32, 0, 0];
        conn.change_property32(
            PropMode::REPLACE, id, atoms.wm_normal_hints,
            atoms.wm_size_hints, &hints,
        )?;
    }

    set_decorated(conn, &win, decorated)?;

    conn.flush()?;
    Ok(win)
}

pub fn set_title(
    conn: &RustConnection, win: &X11Window, atoms: &Atoms, title: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    conn.change_property8(
        PropMode::REPLACE, win.id, atoms.wm_name, AtomEnum::STRING, title.as_bytes(),
    )?;
    conn.change_property8(
        PropMode::REPLACE, win.id, atoms.net_wm_name, atoms.net_utf8_string, title.as_bytes(),
    )?;
    Ok(())
}

pub fn put_image(
    conn: &RustConnection, win: &X11Window, width: u32, height: u32, data: &[u32],
) -> Result<(), Box<dyn std::error::Error>> {
    let bytes: &[u8] = bytemuck::cast_slice(data);
    conn.put_image(
        ImageFormat::Z_PIXMAP, win.id, win.gc, width as u16, height as u16,
        0, 0, 0, win.depth, bytes,
    )?;

    conn.flush()?;
    Ok(())
}

pub fn map(conn: &RustConnection, win: &X11Window) -> Result<(), Box<dyn std::error::Error>> {
    conn.map_window(win.id)?;
    conn.flush()?;
    Ok(())
}

pub fn unmap(conn: &RustConnection, win: &X11Window) -> Result<(), Box<dyn std::error::Error>> {
    conn.unmap_window(win.id)?;
    conn.flush()?;
    Ok(())
}

pub fn raise(conn: &RustConnection, win: &X11Window) -> Result<(), Box<dyn std::error::Error>> {
    conn.configure_window(
        win.id,
        &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
    )?;
    conn.flush()?;
    Ok(())
}

pub fn move_resize(
    conn: &RustConnection, win: &X11Window, x: i32, y: i32, w: u16, h: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    conn.configure_window(
        win.id,
        &ConfigureWindowAux::new().x(x).y(y).width(w as u32).height(h as u32),
    )?;
    conn.flush()?;
    Ok(())
}

pub fn destroy(conn: &RustConnection, win: &X11Window) -> Result<(), Box<dyn std::error::Error>> {
    conn.free_gc(win.gc)?;
    if win.colormap != x11rb::NONE {
        conn.free_colormap(win.colormap)?;
    }
    conn.destroy_window(win.id)?;
    conn.flush()?;
    Ok(())
}

pub fn set_window_type(
    conn: &RustConnection, win: &X11Window, atoms: &Atoms, kind: WindowType,
) -> Result<(), Box<dyn std::error::Error>> {
    let type_atom = conn.intern_atom(false, kind.atom_name())?.reply()?.atom;
    conn.change_property32(
        PropMode::REPLACE, win.id, atoms.net_wm_window_type, AtomEnum::ATOM, &[type_atom],
    )?;
    conn.flush()?;
    Ok(())
}

pub fn set_decorated(
    conn: &RustConnection, win: &X11Window, decorated: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let motif = conn.intern_atom(false, b"_MOTIF_WM_HINTS")?.reply()?.atom;
    let hints: [u32; 5] = if decorated { [2, 0, 1, 0, 0] } else { [2, 0, 0, 0, 0] };
    conn.change_property32(PropMode::REPLACE, win.id, motif, motif, &hints)?;
    conn.flush()?;
    Ok(())
}

pub fn set_strut(
    conn: &RustConnection, win: &X11Window, atoms: &Atoms,
    edge: u32, thickness: u32, length: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let strut: [u32; 12] = match edge {
        0 => [thickness, 0, 0, 0, 0, length, 0, 0, 0, 0, 0, 0],
        1 => [0, thickness, 0, 0, 0, 0, 0, length, 0, 0, 0, 0],
        2 => [0, 0, thickness, 0, 0, 0, 0, 0, 0, length, 0, 0],
        3 => [0, 0, 0, thickness, 0, 0, 0, 0, 0, 0, 0, length],
        _ => return Ok(()),
    };
    conn.change_property32(
        PropMode::REPLACE, win.id, atoms.net_wm_strut_partial,
        AtomEnum::CARDINAL, &strut,
    )?;
    conn.flush()?;
    Ok(())
}

pub fn clear_strut(
    conn: &RustConnection, win: &X11Window, atoms: &Atoms,
) -> Result<(), Box<dyn std::error::Error>> {
    let strut: [u32; 12] = [0; 12];
    conn.change_property32(
        PropMode::REPLACE, win.id, atoms.net_wm_strut_partial,
        AtomEnum::CARDINAL, &strut,
    )?;
    conn.flush()?;
    Ok(())
}
