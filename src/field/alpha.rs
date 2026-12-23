//! Блендинг цвета с alpha поля.
//!
//! Одна ответственность: `Color + alpha -> Color`. Чистая функция,
//! без буфера и без дерева. Используется в `render.rs`, чтобы залить
//! фон поля с учётом накопленной alpha (`parent_alpha * self.alpha`).
//!
//! Здесь НЕТ:
//! - обхода дерева (это `render.rs`);
//! - записи в буфер (это `buffer::put_pixel`).

use crate::color::Color;

/// Применить alpha (0.0..=1.0) к цвету.
///
/// Умножает `color.a()` на `alpha` и клампит результат. `alpha = 1.0`
/// — цвет как есть; `alpha = 0.0` — полностью прозрачный; иначе —
/// пропорционально.
pub fn apply_alpha(color: Color, alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    if a >= 1.0 {
        return color;
    }
    if a <= 0.0 {
        return Color::TRANSPARENT;
    }
    let src_a = color.a() as f32;
    let out_a = (src_a * a).round().clamp(0.0, 255.0) as u32;
    Color((color.0 & 0x00FF_FFFF) | (out_a << 24))
}