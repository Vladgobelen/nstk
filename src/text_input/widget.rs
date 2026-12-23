//! Виджет «Однострочное поле ввода» (`TextInput`) поверх `Field`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use crate::color::Color;
use crate::field::{Field, TextAnchor};
use crate::font::Font;
use crate::x11::keyboard::KeyEvent;

#[derive(Clone)]
pub struct TextInputStyle {
    pub bg: Color,
    pub bg_hover: Color,
    pub border: Color,
    pub border_hover: Color,
    pub border_focused: Color,
    pub border_width: i32,
    pub border_radius: (i32, i32, i32, i32),
    pub text_color: Color,
    pub placeholder_color: Color,
    pub text_size: f32,
    pub padding: i32,
    pub font: Option<Arc<Font>>,
}

impl Default for TextInputStyle {
    fn default() -> Self {
        Self {
            bg: Color::rgb(0x16, 0x18, 0x22),
            bg_hover: Color::rgb(0x1C, 0x1F, 0x2C),
            border: Color::rgb(0x4A, 0x52, 0x6E),
            border_hover: Color::rgb(0x68, 0x88, 0xC0),
            border_focused: Color::rgb(0x78, 0xA0, 0xE8),
            border_width: 1,
            border_radius: (4, 4, 4, 4),
            text_color: Color::WHITE,
            placeholder_color: Color::rgb(0x88, 0x90, 0xA4),
            text_size: 12.0,
            padding: 6,
            font: None,
        }
    }
}

pub struct TextInput {
    pub field: Field,
    value: Rc<RefCell<String>>,
    caret: Rc<Cell<usize>>,
    placeholder: Rc<RefCell<String>>,
    style: TextInputStyle,
    on_change: Rc<RefCell<Option<Box<dyn FnMut(&str)>>>>,
    on_submit: Rc<RefCell<Option<Box<dyn FnMut(&str)>>>>,
}

impl TextInput {
    pub fn new(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        value: impl Into<String>,
        placeholder: impl Into<String>,
        style: TextInputStyle,
    ) -> Self {
        let initial_val = value.into();
        let initial_ph = placeholder.into();
        let initial_caret = initial_val.chars().count();

        let mut field = Field::new(x, y, w, h);
        field.set_bg(Some(style.bg));
        field.set_bg_hover(Some(style.bg_hover));
        field.set_border(Some(style.border_focused));
        field.set_border_hover(Some(style.border_hover));
        field.set_border_width(style.border_width);
        let (tl, tr, br, bl) = style.border_radius;
        field.set_border_radius_each(tl, tr, br, bl);
        field.set_text_size(style.text_size);
        field.set_text_anchor(TextAnchor::TopLeft { padding: style.padding });
        field.set_text_one_line(true);
        field.set_closes_popup(false);
        field.focused = true;

        let value_rc = Rc::new(RefCell::new(initial_val));
        let caret_rc = Rc::new(Cell::new(initial_caret));
        let ph_rc = Rc::new(RefCell::new(initial_ph));
        let on_change: Rc<RefCell<Option<Box<dyn FnMut(&str)>>>> = Rc::new(RefCell::new(None));
        let on_submit: Rc<RefCell<Option<Box<dyn FnMut(&str)>>>> = Rc::new(RefCell::new(None));

        sync_display(
            &mut field,
            &value_rc.borrow(),
            caret_rc.get(),
            &ph_rc.borrow(),
            &style,
        );

        let v_click = Rc::clone(&value_rc);
        let c_click = Rc::clone(&caret_rc);
        let p_click = Rc::clone(&ph_rc);
        let st_click = style.clone();
        field.set_on_click(move |f, lx, _ly, button| {
            if button == 1 {
                let was_focused = f.focused;
                f.set_focused(true);
                f.set_border(Some(st_click.border_focused));
                let actual_size = f.text_ref().map(|t| t.size).unwrap_or(st_click.text_size);
                let s = v_click.borrow();
                let cur_caret = if was_focused { Some(c_click.get()) } else { None };
                let idx = caret_index_from_x(
                    &s,
                    cur_caret,
                    lx,
                    st_click.padding,
                    actual_size,
                    st_click.font.as_deref(),
                );
                c_click.set(idx);
                sync_display(f, &s, idx, &p_click.borrow(), &st_click);
            }
        });

        let v_key = Rc::clone(&value_rc);
        let c_key = Rc::clone(&caret_rc);
        let p_key = Rc::clone(&ph_rc);
        let cb_change = Rc::clone(&on_change);
        let cb_submit = Rc::clone(&on_submit);
        let st_key = style.clone();

        field.set_on_key_event(move |f, key, _mods| {
            let mut s = v_key.borrow_mut();
            let mut chars: Vec<char> = s.chars().collect();
            let mut pos = c_key.get().min(chars.len());
            let mut text_modified = false;

            match key {
                KeyEvent::Enter => {
                    if let Some(cb) = cb_submit.borrow_mut().as_mut() {
                        cb(&s);
                    }
                    return true;
                }
                KeyEvent::Left => {
                    if pos > 0 {
                        pos -= 1;
                        c_key.set(pos);
                    }
                }
                KeyEvent::Right => {
                    if pos < chars.len() {
                        pos += 1;
                        c_key.set(pos);
                    }
                }
                KeyEvent::Home => {
                    pos = 0;
                    c_key.set(pos);
                }
                KeyEvent::End => {
                    pos = chars.len();
                    c_key.set(pos);
                }
                KeyEvent::Backspace => {
                    if pos > 0 {
                        chars.remove(pos - 1);
                        pos -= 1;
                        *s = chars.into_iter().collect();
                        c_key.set(pos);
                        text_modified = true;
                    }
                }
                KeyEvent::Delete => {
                    if pos < chars.len() {
                        chars.remove(pos);
                        *s = chars.into_iter().collect();
                        c_key.set(pos);
                        text_modified = true;
                    }
                }
                KeyEvent::Char(ch) if !ch.is_control() => {
                    chars.insert(pos, ch);
                    pos += 1;
                    *s = chars.into_iter().collect();
                    c_key.set(pos);
                    text_modified = true;
                }
                _ => return false,
            }

            sync_display(f, &s, c_key.get(), &p_key.borrow(), &st_key);

            if text_modified {
                if let Some(cb) = cb_change.borrow_mut().as_mut() {
                    cb(&s);
                }
            }
            true
        });

        Self {
            field,
            value: value_rc,
            caret: caret_rc,
            placeholder: ph_rc,
            style,
            on_change,
            on_submit,
        }
    }

    pub fn value(&self) -> String {
        self.value.borrow().clone()
    }

    pub fn set_value(&mut self, val: impl Into<String>) {
        let s = val.into();
        let len = s.chars().count();
        *self.value.borrow_mut() = s.clone();
        self.caret.set(len);
        sync_display(
            &mut self.field,
            &s,
            len,
            &self.placeholder.borrow(),
            &self.style,
        );
    }

    pub fn set_on_change<F>(&mut self, f: F) -> &mut Self
    where
        F: FnMut(&str) + 'static,
    {
        *self.on_change.borrow_mut() = Some(Box::new(f));
        self
    }

    pub fn set_on_submit<F>(&mut self, f: F) -> &mut Self
    where
        F: FnMut(&str) + 'static,
    {
        *self.on_submit.borrow_mut() = Some(Box::new(f));
        self
    }

    pub fn into_field(self) -> Field {
        self.field
    }
}

fn caret_index_from_x(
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

fn sync_display(
    field: &mut Field,
    val: &str,
    caret: usize,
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
    } else {
        field.set_text_color(style.text_color);
        if field.focused {
            let chars: Vec<char> = val.chars().collect();
            let idx = caret.min(chars.len());
            let left: String = chars[..idx].iter().collect();
            let right: String = chars[idx..].iter().collect();
            field.set_text(format!("{left}|{right}"));
        } else {
            field.set_text(val);
        }
    }
}
