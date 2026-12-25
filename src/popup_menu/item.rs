//! Типы пунктов и стилей всплывающего меню (`PopupMenu`).

use crate::color::Color;
use crate::field::TextAnchor;

#[derive(Clone)]
pub enum MenuActionKind {
    None,
    Run(String),
    CloseGroup(Vec<u32>),
    TogglePanelLock,
    ToggleWidgetsLock,
    Custom(String),
}

#[derive(Clone)]
pub struct PopupMenuItem {
    pub label: String,
    pub action: MenuActionKind,
    pub icon: Option<(i32, i32, Vec<u32>)>,
    pub shortcut: Option<String>,
    pub submenu: Option<Vec<PopupMenuItem>>,
    pub is_separator: bool,
}

impl PopupMenuItem {
    pub fn new(label: impl Into<String>, action: MenuActionKind) -> Self {
        Self {
            label: label.into(),
            action,
            icon: None,
            shortcut: None,
            submenu: None,
            is_separator: false,
        }
    }

    pub fn with_icon(mut self, w: i32, h: i32, pixels: Vec<u32>) -> Self {
        self.icon = Some((w, h, pixels));
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn with_submenu(mut self, items: Vec<PopupMenuItem>) -> Self {
        self.submenu = Some(items);
        self
    }

    pub fn separator() -> Self {
        Self {
            label: String::new(),
            action: MenuActionKind::None,
            icon: None,
            shortcut: None,
            submenu: None,
            is_separator: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct PopupStyle {
    pub bg: Color,
    pub bg_hover: Color,
    pub bg_pressed: Color,
    pub border: Color,
    pub border_hover: Color,
    pub border_width: i32,
    pub window_radius: (i32, i32, i32, i32),
    pub item_radius: (i32, i32, i32, i32),
    pub text_color: Color,
    pub text_anchor: TextAnchor,
}

impl Default for PopupStyle {
    fn default() -> Self {
        Self {
            bg: Color::rgb(0x28, 0x2A, 0x34),
            bg_hover: Color::rgb(0x3E, 0x4A, 0x68),
            bg_pressed: Color::rgb(0x32, 0x3C, 0x56),
            border: Color::rgb(0x4A, 0x4E, 0x5E),
            border_hover: Color::rgb(0x68, 0x88, 0xC0),
            border_width: 1,
            window_radius: (6, 6, 6, 6),
            item_radius: (4, 4, 4, 4),
            text_color: Color::rgb(0xF0, 0xF0, 0xF5),
            text_anchor: TextAnchor::TopLeft { padding: 10 },
        }
    }
}
