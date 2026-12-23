//! Разложение текста на строки, подбор размера, отрисовка.

use crate::buffer::PixelBuffer;
use crate::color::Color;
use crate::font::Font;
use crate::geometry::Rect;

use super::TextAnchor;

/// Разбить текст на строки с учётом явных `\n` и переноса по ширине.
///
/// - `\n` — жёсткий перенос (пустая строка между `\n\n` сохраняется);
/// - пробелы внутри абзаца — мягкий перенос (wrap по `max_w`);
/// - слово длиннее строки — режется посимвольно (Unicode-safe).
///
/// Ширина считается через `text_width`, который использует цепочку
/// шрифтов — поэтому кириллица/эмодзи учитываются корректно.
pub fn wrap(text: &str, font: &Font, size: f32, max_w: i32) -> Vec<String> {
    let max_w = max_w.max(1) as f32;
    let mut lines: Vec<String> = Vec::new();

    for paragraph in text.split('\n') {
        let mut current = String::new();
        let mut current_w = 0.0f32;

        for word in paragraph.split_whitespace() {
            let word_w = font.text_width(word, size);
            let space_w = if current.is_empty() {
                0.0
            } else {
                font.text_width(" ", size)
            };

            if !current.is_empty() && current_w + space_w + word_w <= max_w {
                current.push(' ');
                current.push_str(word);
                current_w += space_w + word_w;
                continue;
            }

            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current_w = 0.0;
            }

            if word_w <= max_w {
                current.push_str(word);
                current_w = word_w;
                continue;
            }

            // Слово длиннее строки — режем посимвольно (UTF-8-safe).
            for ch in word.chars() {
                let ch_str = ch.to_string();
                let ch_w = font.text_width(&ch_str, size);
                if current_w + ch_w > max_w && !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                    current_w = 0.0;
                }
                current.push(ch);
                current_w += ch_w;
            }
        }

        lines.push(current);
    }

    lines
}

/// Подобрать размер шрифта так, чтобы текст (многострочный, с учётом wrap)
/// поместился в `area`.
pub fn fit_size(text: &str, area: Rect, padding: i32, font: &Font, max_size: f32) -> f32 {
    let max_w = (area.w - 2 * padding).max(1) as f32;
    let max_h = (area.h - 2 * padding).max(1) as f32;
    if max_h <= 0.0 {
        return 1.0;
    }

    let mut lo = 1.0f32;
    let mut hi = max_size.max(1.0);
    let mut best = 1.0f32;

    let fits = |size: f32| -> bool {
        let lines = wrap(text, font, size, max_w as i32);
        let lh = font.line_height(size);
        if lh <= 0.0 {
            return false;
        }
        let block_h = lines.len() as f32 * lh;
        block_h <= max_h
    };

    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if fits(mid) {
            best = mid;
            lo = mid;
        } else {
            hi = mid;
        }
    }
    best
}

/// Подобрать размер шрифта так, чтобы `text` (одной строкой) влез
/// в `max_w × max_h`.
pub fn fit_size_one_line(
    text: &str,
    max_w: i32,
    max_h: i32,
    font: &Font,
    max_size: f32,
) -> f32 {
    if text.is_empty() {
        return max_size.max(1.0);
    }
    let max_w = max_w.max(1) as f32;
    let max_h = max_h.max(1) as f32;

    let mut lo = 1.0f32;
    let mut hi = max_size.max(1.0);
    let mut best = 1.0f32;
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        let w = font.text_width(text, mid);
        let h = font.line_height(mid);
        if w <= max_w && h <= max_h {
            best = mid;
            lo = mid;
        } else {
            hi = mid;
        }
    }
    best
}

#[allow(clippy::too_many_arguments)]
pub fn render_text(
    buf: &mut PixelBuffer,
    area: Rect,
    text: &str,
    anchor: TextAnchor,
    size: f32,
    color: Color,
    font: &Font,
    alpha: f32,
) {
    let size = if size > 0.0 { size } else { 14.0 };
    if size <= 0.0 {
        return;
    }

    let color = super::apply_alpha(color, alpha);
    if color.a() == 0 {
        return;
    }

    let (padding, centered_x, from_bottom, centered_block) = match anchor {
        TextAnchor::TopLeft { padding } => (padding, false, false, false),
        TextAnchor::CenterTop { padding } => (padding, true, false, false),
        TextAnchor::CenterBottom { padding } => (padding, true, true, false),
        TextAnchor::Center { padding } => (padding, true, false, true),
    };

    let lines = wrap(text, font, size, area.w - 2 * padding);
    if lines.is_empty() {
        return;
    }

    let line_h = font.line_height(size).ceil() as i32;
    if line_h <= 0 {
        return;
    }

    let n = lines.len() as i32;
    let block_h = n * line_h;

    let mut y = if centered_block {
        area.y + (area.h - block_h) / 2
    } else if from_bottom {
        area.y + area.h - padding - line_h
    } else {
        area.y + padding
    };

    let iter: Box<dyn Iterator<Item = &String>> = if from_bottom {
        Box::new(lines.iter().rev())
    } else {
        Box::new(lines.iter())
    };

    for line in iter {
        // Пустая строка (от `\n`) — просто сдвигаем y, не рисуем.
        if !line.is_empty() {
            let x = if centered_x {
                let lw = font.text_width(line, size) as i32;
                area.x + (area.w - lw) / 2
            } else {
                area.x + padding
            };

            buf.draw_text(x, y, line, color, size, font);
        }

        if from_bottom {
            y -= line_h;
        } else {
            y += line_h;
        }
    }
}