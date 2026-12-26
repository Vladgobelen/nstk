//! Вычисление позиции каретки по координате X и форматирование отображаемого текста с курсором и выделением.

use crate::field::Field;
use crate::font::Font;

use super::TextInputStyle;

pub(super) fn caret_index_from_x(
    val: &str,
    visible_caret: Option<usize>,
    lx: i32,
    padding: i32,
    text_size: f32,
    font: Option<&Font>,
) -> usize {
    let chars: Vec<char> = val.chars().collect();
    if chars.is_empty() {
        return 0;
    }
    let rel_x = (lx - padding).max(0) as f32;

    if let Some(f) = font {
        let mut rendered_prefix = String::new();
        let mut prev_w = 0.0f32;
        for (i, &ch) in chars.iter().enumerate() {
            if visible_caret == Some(i) {
                rendered_prefix.push('|');
                prev_w = f.text_width(&rendered_prefix, text_size);
            }
            rendered_prefix.push(ch);
            let next_w = f.text_width(&rendered_prefix, text_size);
            let mid = (prev_w + next_w) * 0.5;
            if rel_x < mid {
                return i;
            }
            prev_w = next_w;
        }
        chars.len()
    } else {
        let approx_char_w = (text_size * 0.56).max(4.0);
        ((rel_x / approx_char_w).round() as usize).min(chars.len())
    }
}

pub(super) fn sync_display(
    field: &mut Field,
    val: &str,
    caret: usize,
    sel_anchor: Option<usize>,
    placeholder: &str,
    style: &TextInputStyle,
) {
    if val.is_empty() {
        field.set_text_color(style.placeholder_color);
        if field.focused {
            if placeholder.is_empty() {
                field.set_text("|");
            } else {
                field.set_text(format!("|{placeholder}"));
            }
        } else {
            field.set_text(placeholder);
        }
        return;
    }

    field.set_text_color(style.text_color);
    if !field.focused {
        field.set_text(val);
        return;
    }

    let chars: Vec<char> = val.chars().collect();
    let len = chars.len();
    let idx = caret.min(len);

    if let Some(anc) = sel_anchor {
        let a = anc.min(len);
        if a != idx {
            let (s0, s1) = if a < idx { (a, idx) } else { (idx, a) };
            let before: String = chars[..s0].iter().collect();
            let selected: String = chars[s0..s1].iter().collect();
            let after: String = chars[s1..].iter().collect();
            field.set_text(format!("{before}[{selected}]{after}"));
            return;
        }
    }

    let left: String = chars[..idx].iter().collect();
    let right: String = chars[idx..].iter().collect();
    field.set_text(format!("{left}|{right}"));
}
