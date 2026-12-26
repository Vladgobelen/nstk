//! Самодостаточный Lua-виджет в тулките `nstk`: сам рендерит `Field`,
//! сам владеет своими `PopupMenu`, `PopupWindow`, `Tooltip`, `Hotkeys` и `TimerFd`.

pub mod events;
pub mod overlay;
pub mod render;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::os::fd::{AsFd, BorrowedFd};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use mlua::{Lua, RegistryKey, Table, Value};
use nix::sys::time::TimeSpec;
use nix::sys::timerfd::{ClockId, Expiration, TimerFd, TimerFlags, TimerSetTimeFlags};

use crate::field::Theme;
use crate::popup_menu::{PopupMenu, PopupStyle};
use crate::popup_window::PopupWindow;
use crate::tooltip::{Tooltip, TooltipStyle};
use crate::x11::{Hotkeys, X11Backend};

use super::sandbox::{create_isolated_env, load_chunk_isolated};

pub type SocketWriteFn = Rc<dyn Fn(&[u8]) -> bool>;

pub enum ActiveOverlay {
    Menu(PopupMenu),
    Window(PopupWindow, Option<(RegistryKey, RegistryKey)>),
}

pub struct LuaWidget {
    pub id: String,
    pub widget_dir: PathBuf,
    pub lua: Rc<Lua>,
    pub x11: Rc<X11Backend>,
    pub env: Table,
    pub api: Table,
    pub state: Table,
    pub incoming_frames: Rc<RefCell<Vec<Vec<u8>>>>,
    pub socket_writer: Rc<RefCell<Option<SocketWriteFn>>>,
    pub requested_length: Rc<Cell<Option<u32>>>,
    pub size_dirty: Rc<Cell<bool>>,
    pub hotkeys: Hotkeys<String>,
    pub hotkeys_dirty: Rc<Cell<bool>>,
    pub timer_fd: Rc<TimerFd>,
    pub timer_active: Rc<Cell<bool>>,
    pub overlay: Option<ActiveOverlay>,
    pub tooltip: Option<Tooltip>,
    pub tooltip_target: Option<crate::geometry::Rect>,
    pub popup_style: PopupStyle,
    pub tooltip_style: TooltipStyle,
    pub tooltip_enabled: bool,
    pub icon_mode: String,
    pub last_panel_bg: u32,
    pub position_str: String,
    pub errors: u32,
    pub disabled: bool,
}

pub(crate) fn is_dark_argb(argb: u32) -> bool {
    let r = ((argb >> 16) & 0xFF) as f32;
    let g = ((argb >> 8) & 0xFF) as f32;
    let b = (argb & 0xFF) as f32;
    (0.2126 * r + 0.7152 * g + 0.0722 * b) < 128.0
}

impl LuaWidget {
    pub fn load(
        lua: Rc<Lua>,
        x11: Rc<X11Backend>,
        id: String,
        widget_path: &Path,
        tooltip_enabled: bool,
        icon_mode: String,
        hotkeys_init: &HashMap<String, String>,
        theme: &Theme,
        position: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let env = create_isolated_env(&lua)?;
        let requested_length = Rc::new(Cell::new(None));
        let size_dirty = Rc::new(Cell::new(false));
        let hotkeys_dirty = Rc::new(Cell::new(false));
        let incoming_frames = Rc::new(RefCell::new(Vec::new()));
        let socket_writer: Rc<RefCell<Option<SocketWriteFn>>> = Rc::new(RefCell::new(None));

        let timer_fd = Rc::new(TimerFd::new(
            ClockId::CLOCK_MONOTONIC,
            TimerFlags::TFD_NONBLOCK | TimerFlags::TFD_CLOEXEC,
        )?);
        let timer_active = Rc::new(Cell::new(false));

        let timer_tbl = lua.create_table()?;
        {
            let tfd = Rc::clone(&timer_fd);
            let act = Rc::clone(&timer_active);
            timer_tbl.set(
                "set_interval_ms",
                lua.create_function(move |_, (_this, ms): (Table, u64)| {
                    if ms == 0 {
                        let _ = tfd.unset();
                        act.set(false);
                    } else {
                        let spec = TimeSpec::from_duration(Duration::from_millis(ms.max(10)));
                        let _ = tfd.set(Expiration::Interval(spec), TimerSetTimeFlags::empty());
                        act.set(true);
                    }
                    Ok(())
                })?,
            )?;
        }
        {
            let tfd = Rc::clone(&timer_fd);
            let act = Rc::clone(&timer_active);
            timer_tbl.set(
                "stop",
                lua.create_function(move |_, _this: Table| {
                    let _ = tfd.unset();
                    act.set(false);
                    Ok(())
                })?,
            )?;
        }
        env.set("timer", timer_tbl)?;

        {
            let x11_ref = Rc::clone(&x11);
            env.set(
                "x11_idle_ms",
                lua.create_function(move |_, ()| Ok(x11_ref.idle_ms()))?,
            )?;
        }

        let size_tbl = lua.create_table()?;
        {
            let len_c = Rc::clone(&requested_length);
            let dirty_c = Rc::clone(&size_dirty);
            size_tbl.set(
                "set_length",
                lua.create_function(move |_, (_this, n): (Table, u32)| {
                    len_c.set(Some(n));
                    dirty_c.set(true);
                    Ok(())
                })?,
            )?;
        }
        env.set("size", size_tbl)?;

        let hk_ctrl = lua.create_table()?;
        {
            let dirty_c = Rc::clone(&hotkeys_dirty);
            hk_ctrl.set(
                "rebind",
                lua.create_function(move |_, _this: Table| {
                    dirty_c.set(true);
                    Ok(())
                })?,
            )?;
        }
        env.set("hotkeys_ctrl", hk_ctrl)?;

        let sock_tbl = lua.create_table()?;
        {
            let inc = Rc::clone(&incoming_frames);
            sock_tbl.set(
                "read",
                lua.create_function(move |lua, _this: Table| {
                    let out = lua.create_table()?;
                    for (i, frame) in inc.borrow().iter().enumerate() {
                        out.set(i + 1, lua.create_string(frame)?)?;
                    }
                    Ok(out)
                })?,
            )?;
        }
        {
            let wr = Rc::clone(&socket_writer);
            sock_tbl.set(
                "write",
                lua.create_function(move |_, (_this, data): (Table, mlua::LuaString)| {
                    let ok = if let Some(ref f) = *wr.borrow() {
                        f(&data.as_bytes())
                    } else {
                        false
                    };
                    Ok(ok)
                })?,
            )?;
        }
        env.set("socket", sock_tbl.clone())?;

        let widget_dir = widget_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));

        let api_val = load_chunk_isolated(&lua, widget_path, &id, env.clone())?;
        let Value::Table(api) = api_val else {
            return Err("widget.lua must return a table".into());
        };

        let state = lua.create_table()?;
        state.set("socket", sock_tbl)?;
        state.set("panel_position", position)?;
        state.set("widget_dir", widget_dir.to_string_lossy().as_ref())?;
        state.set("widget_id", id.as_str())?;

        let hk_tbl = lua.create_table()?;
        for (k, v) in hotkeys_init {
            hk_tbl.set(k.as_str(), v.as_str())?;
        }
        state.set("hotkeys", hk_tbl)?;

        let init_theme = lua.create_table()?;
        init_theme.set("panel_bg", theme.bg.0)?;
        init_theme.set("panel_fg", theme.fg.0)?;
        state.set("theme", init_theme)?;

        let mut popup_style = PopupStyle::default();
        popup_style.bg = theme.bg;
        popup_style.text_color = theme.fg;

        let mut tooltip_style = TooltipStyle::default();
        tooltip_style.bg = theme.bg;
        tooltip_style.text_color = theme.fg;

        let mut w = Self {
            id,
            widget_dir,
            lua,
            x11,
            env,
            api,
            state,
            incoming_frames,
            socket_writer,
            requested_length,
            size_dirty,
            hotkeys: Hotkeys::default(),
            hotkeys_dirty,
            timer_fd,
            timer_active,
            overlay: None,
            tooltip: None,
            tooltip_target: None,
            popup_style,
            tooltip_style,
            tooltip_enabled,
            icon_mode,
            last_panel_bg: theme.bg.0,
            position_str: position.to_string(),
            errors: 0,
            disabled: false,
        };

        if let Ok(len) = w.api.get::<u32>("length") {
            w.requested_length.set(Some(len));
        }
        w.sync_widget_icon();
        w.rebind_hotkeys();
        Ok(w)
    }

    pub fn timer_fd(&self) -> Option<BorrowedFd<'_>> {
        if self.timer_active.get() && !self.disabled {
            Some(self.timer_fd.as_fd())
        } else {
            None
        }
    }

    pub fn set_socket_writer(&self, writer: Option<SocketWriteFn>) {
        *self.socket_writer.borrow_mut() = writer;
    }

    pub fn layer(&self) -> i32 {
        self.api.get::<i32>("layer").unwrap_or(0)
    }

    pub fn set_position_str(&mut self, pos: &str) {
        self.position_str = pos.to_string();
        let _ = self.state.set("panel_position", pos);
    }

    pub fn set_host_flags(&self, panel_locked: bool, widgets_locked: bool, centered: bool) {
        let _ = self.state.set("panel_locked", panel_locked);
        let _ = self.state.set("widgets_locked", widgets_locked);
        let _ = self.state.set("panel_centered", centered);
    }

    pub fn set_bool_state(&self, key: &str, val: bool) {
        let _ = self.state.set(key, val);
    }

    pub fn rebind_hotkeys(&mut self) {
        let mut map = HashMap::new();
        if let Ok(tbl) = self.state.get::<Table>("hotkeys") {
            for pair in tbl.pairs::<String, String>().flatten() {
                let c = pair.1.trim();
                if !pair.0.is_empty() && !c.is_empty() {
                    map.insert(pair.0, c.to_string());
                }
            }
        }
        let conn = self.x11.conn.borrow();
        self.hotkeys.clear(&conn, self.x11.root);
        if !map.is_empty() {
            self.hotkeys
                .bind_owner(&conn, self.x11.root, self.id.clone(), &map);
        }
    }

    pub fn clear_hotkeys(&mut self) {
        let conn = self.x11.conn.borrow();
        self.hotkeys.clear(&conn, self.x11.root);
    }

    pub fn sync_widget_icon(&self) {
        let mode = self
            .state
            .get::<String>("icon_mode")
            .unwrap_or_else(|_| self.icon_mode.clone());
        let dark = is_dark_argb(self.last_panel_bg);
        let _ = self.state.set("is_dark_theme", dark);
        let _ = self.state.set("icon_mode", mode.as_str());
        let default_icon = self.widget_dir.join("icon.png");
        if default_icon.is_file() {
            let _ = self
                .state
                .set("widget_icon", default_icon.to_string_lossy().as_ref());
        } else {
            let _ = self.state.set("widget_icon", Value::Nil);
        }
    }

    pub fn refresh_size(
        &mut self,
        field: &mut crate::Field,
        panel_len: i32,
        thickness: u32,
        vertical: bool,
    ) -> bool {
        if self.disabled {
            return false;
        }
        let dirty = self.size_dirty.replace(false);
        let unset = field.w <= 1 && field.h <= 1;
        if !dirty && !unset {
            return false;
        }

        let margin: u32 = self.api.get("margin").unwrap_or(1);
        let across = thickness.saturating_sub(2 * margin).max(1);
        let size_mode: String = self.api.get("size_mode").unwrap_or_else(|_| "fixed".into());

        let along = if let Some(len) = self.requested_length.get() {
            if len == 0 {
                panel_len.max(1) as u32
            } else {
                len.max(1)
            }
        } else if size_mode == "fixed" {
            self.api.get::<u32>("length").unwrap_or(32).max(1)
        } else {
            panel_len.max(1) as u32
        };

        let (w, h) = if vertical {
            (across, along)
        } else {
            (along, across)
        };

        if field.w != w as i32 || field.h != h as i32 {
            field.set_size(w as i32, h as i32);
            true
        } else {
            false
        }
    }

    pub(crate) fn mark_error(&mut self) {
        self.errors += 1;
        if self.errors >= 3 && !self.disabled {
            self.disabled = true;
            let _ = self.timer_fd.unset();
            self.timer_active.set(false);
            self.close_overlay();
            self.hide_tooltip();
            eprintln!(
                "[nstk][lua] widget '{}' disabled after {} errors",
                self.id, self.errors
            );
        }
    }

    pub(crate) fn mark_ok(&mut self) {
        self.errors = 0;
    }
}

impl Drop for LuaWidget {
    fn drop(&mut self) {
        let _ = self.timer_fd.unset();
        self.close_overlay();
        self.hide_tooltip();
        self.clear_hotkeys();
    }
}
