//! Поле — базовый элемент NSTK.

pub mod alpha;
pub mod anchor;
pub mod api;
pub mod event;
pub mod hit;
pub mod kind;
pub mod layout;
pub mod parts;
pub mod render;
pub mod run;
pub mod text;
pub mod tree;
pub mod window;

pub use alpha::apply_alpha;
pub use anchor::{Anchor, HAlign, OffsetX, OffsetY, Scale, VAlign};
pub use kind::FieldKind;
pub use parts::{
    AnchorState, BorderStyle, Callbacks, Image, Text, WindowState,
};

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use crate::buffer::PixelBuffer;
use crate::color::Color;
use crate::font::Font;
use crate::geometry::Rect;
use crate::x11::window::WindowType;
use crate::x11::X11Backend;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalidate {
    SelfOnly,
    Recursive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAnchor {
    TopLeft { padding: i32 },
    CenterTop { padding: i32 },
    CenterBottom { padding: i32 },
    Center { padding: i32 },
}

impl Default for TextAnchor {
    fn default() -> Self {
        TextAnchor::TopLeft { padding: 4 }
    }
}

pub type DrawFn = dyn Fn(&mut PixelBuffer, Rect, &Theme, f32);

pub type ClickFn = Box<dyn FnMut(&mut Field, i32, i32, u8)>;
pub type HoverFn = Box<dyn FnMut(&mut Field, i32, i32) -> bool>;
pub type KeyFn = Box<dyn FnMut(&mut Field, char, u16) -> bool>;

#[derive(Clone)]
pub struct Theme {
    pub bg: Color,
    pub fg: Color,
    pub font: Arc<Font>,
    pub font_size: f32,
}

/// Поле. «Горячие» поля — прямо здесь, «холодные» — за `Option<Box<...>>`.
pub struct Field {
    // ---- Геометрия (горячее) ----
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,

    // ---- Слой и вид (горячее) ----
    pub layer: u8,
    pub alpha: f32,
    pub alpha_isolate: bool,
    pub visible: bool,
    pub kind: FieldKind,

    // ---- Drag (горячее) ----
    pub draggable: bool,
    pub drag_button: u8,
    pub(crate) dragging: bool,
    pub(crate) last_cursor: (i32, i32),
    pub(crate) drag_start_pos: (i32, i32),
    pub(crate) drag_offset: (i32, i32),
    pub(crate) drag_lock: Rc<Cell<bool>>,

    // ---- Dirty (горячее) ----
    pub(crate) dirty: bool,

    // ---- Ограничения и вырез (горячее) ----
    pub bounds: Option<Rect>,
    pub clip_hole: Option<Rect>,
    pub clamp_to_screen: bool,
    pub clamp_to_parent: bool,
    pub grab_pointer: bool,
    pub closes_popup: bool,

    // ---- Фон и состояние (горячее) ----
    pub bg_color: Option<Color>,
    pub bg_hover: Option<Color>,
    pub bg_pressed: Option<Color>,
    pub pressed: bool,
    pub hovered: bool,

    // ---- Дерево (горячее) ----
    pub children: Vec<Box<Field>>,

    // ---- Фокус клавиатуры ----
    pub focused: bool,

    // ---- Холодное: за Option<Box<...>> ----
    pub text: Option<Box<Text>>,
    pub border: Option<Box<BorderStyle>>,
    pub callbacks: Option<Box<Callbacks>>,
    pub image: Option<Box<Image>>,
    pub anchor_state: Option<Box<AnchorState>>,
    pub(crate) window: Option<Box<WindowState>>,
    pub(crate) x11: Option<Rc<X11Backend>>,
}

impl Field {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        let w = w.max(1);
        let h = h.max(1);
        Self {
            x, y, w, h,
            layer: 0,
            alpha: 1.0,
            alpha_isolate: false,
            visible: true,
            kind: FieldKind::Child,
            draggable: false,
            drag_button: 1,
            dragging: false,
            last_cursor: (0, 0),
            drag_start_pos: (0, 0),
            drag_offset: (0, 0),
            drag_lock: Rc::new(Cell::new(true)),
            dirty: true,
            bounds: None,
            clip_hole: None,
            clamp_to_screen: false,
            clamp_to_parent: false,
            grab_pointer: false,
            closes_popup: false,
            bg_color: None,
            bg_hover: None,
            bg_pressed: None,
            pressed: false,
            hovered: false,
            children: Vec::new(),
            focused: false,
            text: None,
            border: None,
            callbacks: None,
            image: None,
            anchor_state: None,
            window: None,
            x11: None,
        }
    }

    pub fn window_with_type(
        x11: Rc<X11Backend>,
        kind: WindowType,
        decorated: bool,
        x: i32,
        y: i32,
        w: u16,
        h: u16,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut f = Self::new(x, y, w as i32, h as i32);
        f.kind = FieldKind::Root;
        window::attach_window(&mut f, x11, x, y, w, h, kind, decorated)?;
        Ok(f)
    }

    pub fn set_clip_hole(&mut self, hole: Option<Rect>) {
        if self.clip_hole != hole {
            self.clip_hole = hole;
            self.dirty = true;
        }
    }

    pub fn set_closes_popup(&mut self, closes: bool) {
        self.closes_popup = closes;
    }

    // ---- API блокировки drag ----

    pub fn lock_drag(&self) {
        self.drag_lock.set(true);
    }

    pub fn unlock_drag(&self) {
        self.drag_lock.set(false);
    }

    pub fn is_drag_locked(&self) -> bool {
        self.drag_lock.get()
    }

    pub fn drag_lock_handle(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.drag_lock)
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }

    pub fn window_id(&self) -> Option<u32> {
        self.window.as_ref().map(|w| w.win.inner.id)
    }

    pub fn buf(&self) -> Option<&PixelBuffer> {
        self.window.as_ref().map(|w| &w.buf)
    }

    pub fn buf_mut(&mut self) -> Option<&mut PixelBuffer> {
        self.window.as_mut().map(|w| &mut w.buf)
    }

    pub fn x11(&self) -> Option<Rc<X11Backend>> {
        self.x11.clone()
    }

    pub(crate) fn resize_buffer(&mut self) {
        if !self.kind.has_window() {
            return;
        }
        if let Some(ws) = self.window.as_mut() {
            if ws.resize_buf(self.w, self.h) {
                self.dirty = true;
            }
        }
    }

    pub fn sync_geometry(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let w = w.max(1);
        let h = h.max(1);
        if self.x == x && self.y == y && self.w == w && self.h == h {
            return;
        }
        self.x = x;
        self.y = y;
        if self.w != w || self.h != h {
            self.w = w;
            self.h = h;
            self.resize_buffer();
        }
        self.dirty = true;
        let local_rect = Rect::new(0, 0, self.w, self.h);
        self.layout_children_for(local_rect);
    }

    fn layout_children_for(&mut self, parent_rect: Rect) {
        for child in &mut self.children {
            child.layout(parent_rect);
        }
    }

    pub fn set_focused(&mut self, focused: bool) {
        if self.focused != focused {
            self.focused = focused;
            self.dirty = true;
        }
    }

    // ---- Хелперы для «холодных» частей ----

    pub(crate) fn text_ref(&self) -> Option<&Text> {
        self.text.as_deref()
    }

    pub(crate) fn text_mut(&mut self) -> &mut Text {
        self.text.get_or_insert_with(|| Box::new(Text::default()))
    }

    #[allow(dead_code)]
    pub(crate) fn border_ref(&self) -> Option<&BorderStyle> {
        self.border.as_deref()
    }

    pub(crate) fn border_mut(&mut self) -> &mut BorderStyle {
        self.border.get_or_insert_with(|| Box::new(BorderStyle::default()))
    }

    #[allow(dead_code)]
    pub(crate) fn callbacks_ref(&self) -> Option<&Callbacks> {
        self.callbacks.as_deref()
    }

    pub(crate) fn callbacks_mut(&mut self) -> &mut Callbacks {
        self.callbacks.get_or_insert_with(|| Box::new(Callbacks::default()))
    }

    pub(crate) fn anchor_state_ref(&self) -> Option<&AnchorState> {
        self.anchor_state.as_deref()
    }

    pub(crate) fn anchor_state_mut(&mut self) -> &mut AnchorState {
        self.anchor_state
            .get_or_insert_with(|| Box::new(AnchorState::default()))
    }

    #[allow(dead_code)]
    pub(crate) fn window_ref(&self) -> Option<&WindowState> {
        self.window.as_deref()
    }

    #[allow(dead_code)]
    pub(crate) fn window_mut(&mut self) -> Option<&mut WindowState> {
        self.window.as_deref_mut()
    }
}
