//! API изменения свойств поля.
//!
//! Папка `api/` — сеттеры для всех свойств `Field`. Разбито по
//! функциональности (файл на тему):
//!
//! - `layer.rs` — слой (z-порядок): `set_layer`, `layer`.
//! - `geometry.rs` — геометрия: `set_position`, `set_size`, `set_rect`.
//! - `visibility.rs` — видимость: `set_visible`, `set_alpha`, `set_alpha_isolate`.
//! - `paint.rs` — фон/рамка/изображение: `set_bg`, `set_border`, `set_image`, `set_pressed`.
//! - `anchor.rs` — привязка: `set_anchor`, `set_scale`, `set_offset`, `set_base_*`.
//! - `text.rs` — текст: `set_text`, `set_text_anchor`, `set_text_size`, ...
//! - `clamp.rs` — ограничения: `set_clamp_to_screen`, `set_clamp_to_parent`, `set_bounds`.
//! - `callbacks.rs` — колбэки: `set_on_click`, `set_on_hover`, `set_on_key`, `set_on_draw`.
//! - `dirty.rs` — dirty: `invalidate`, `is_dirty`, `clear_dirty`, `mark_dirty`, `mark_clean`.
//! - `window.rs` — окно: `set_window_type`, `set_title`, `set_strut`, ...
//!
//! ## Правила
//!
//! Каждый сеттер:
//! - меняет свойство только если значение реально изменилось
//!   (`dirty = true` только тогда);
//! - не делает неявных проверок (клампинг — в `clamp.rs`, не в `geometry.rs`);
//! - для окна — делегирует в `FieldWindow` (это `window.rs`).

pub mod anchor;
pub mod callbacks;
pub mod clamp;
pub mod dirty;
pub mod geometry;
pub mod layer;
pub mod paint;
pub mod text;
pub mod visibility;
pub mod window;