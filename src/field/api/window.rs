//! API окна (делегирует в `FieldWindow`).
//!
//! После декомпозиции `Field`:
//! - `win` больше не поле — живёт в `self.window: Option<Box<WindowState>>`
//!   (`WindowState { win, buf, x11 }`).
//! - `win_type`, `decorated` — внутри `WindowState.win` (`FieldWindow`).
//! - `title`, `strut` — через `FieldWindow` (методы `set_title`,
//!   `set_strut`, `clear_strut`).
//! - `grab_pointer` — остаётся прямо в `Field` (горячее, читается
//!   в `show`/`hide`/`handle_click`).
//!
//! Сигнатуры всех методов (`window_type`, `is_decorated`,
//! `set_window_type`, `set_decorated`, `set_title`, `set_strut`,
//! `clear_strut`, `set_grab_pointer`) не меняются.

use crate::field::Field;
use crate::x11::window::WindowType;

impl Field {
    pub fn window_type(&self) -> Option<WindowType> {
        self.window.as_ref().map(|w| w.win.win_type)
    }

    pub fn is_decorated(&self) -> bool {
        self.window
            .as_ref()
            .map(|w| w.win.decorated)
            .unwrap_or(false)
    }

    pub fn set_window_type(
        &mut self,
        kind: WindowType,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ws) = self.window.as_mut() {
            ws.win.set_type(kind)?;
            self.dirty = true;
        }
        Ok(())
    }

    pub fn set_decorated(
        &mut self,
        decorated: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ws) = self.window.as_mut() {
            ws.win.set_decorated(decorated)?;
            self.dirty = true;
        }
        Ok(())
    }

    pub fn set_title(
        &mut self,
        title: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ws) = self.window.as_ref() {
            ws.win.set_title(title)?;
        }
        self.dirty = true;
        Ok(())
    }

    pub fn set_strut(
        &mut self,
        edge: u32,
        thickness: u32,
        length: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ws) = self.window.as_ref() {
            ws.win.set_strut(edge, thickness, length)?;
        }
        Ok(())
    }

    pub fn clear_strut(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ws) = self.window.as_ref() {
            ws.win.clear_strut()?;
        }
        Ok(())
    }

    pub fn set_grab_pointer(&mut self, grab: bool) {
        self.grab_pointer = grab;
    }
}