//! «Холодные» части `Field`, вынесенные в отдельные структуры.
//!
//! Идея: `Field` держит «горячие» поля (x/y/w/h, layer, visible, dirty,
//! children, pressed/hovered, ...) прямо у себя, а редкие блоки —
//! за `Option<Box<...>>`. У `Child` без текста/рамки/колбэков/окна
//! все `None`, и `Field` весит немного.
//!
//! Здесь:
//! - `Text` — текст (content, anchor, size, color, fit, one_line).
//! - `BorderStyle` — рамка (color, width, hover, pressed, radius).
//! - `Callbacks` — колбэки (on_click, on_hover, on_key, on_draw).
//! - `Image` — изображение (w, h, pixels).
//! - `AnchorState` — привязка (anchor, scale, offset_*, base_*).
//! - `WindowState` — X11-окно + буфер (win, buf, x11).
//!
//! API `Field` (`set_text`, `set_border`, `set_on_click`, ...) не меняется —
//! методы внутри работают через `get_or_insert_with` и геттеры.

pub mod anchor_state;
pub mod border;
pub mod callbacks;
pub mod image;
pub mod text;
pub mod window_state;

pub use anchor_state::AnchorState;
pub use border::BorderStyle;
pub use callbacks::Callbacks;
pub use image::Image;
pub use text::Text;
pub use window_state::WindowState;