//! Виджет «Однострочное поле ввода» (`TextInput`) поверх `Field` с поддержкой выделения и буфера обмена.

use std::cell::{Cell, RefCell};
use std::io::Write;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::Arc;

use crate::color::Color;
use crate::field::{Field, TextAnchor};
use crate::font::Font;
use crate::x11::keyboard::KeyEvent;

use super::caret::{caret_index_from_x, sync_display};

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

fn copy_to_clipboard(text: &str) {
    if text.is_empty() {
        return;
    }
    for (cmd, args) in [
        ("xclip", &["-selection", "clipboard"][..]),
        ("xsel", &["--clipboard", "--input"][..]),
    ] {
        if let Ok(mut child) = Command::new(cmd)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
            return;
        }
    }
}

fn paste_from_clipboard() -> Option<String> {
    for (cmd, args) in [
        ("xclip", &["-o", "-selection", "clipboard"][..]),
        ("xsel", &["--clipboard", "--output"][..]),
    ] {
        if let Ok(out) = Command::new(cmd).args(args).output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout)
                    .replace(['\r', '\n'], "");
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
    }
    None
}

fn selection_range(caret: usize, anchor: Option<usize>, len: usize) -> Option<(usize, usize)> {
    let anc = anchor?.min(len);
    let cur = caret.min(len);
    if anc == cur {
        None
    } else if anc < cur {
        Some((anc, cur))
    } else {
        Some((cur, anc))
    }
}

fn delete_selection(chars: &mut Vec<char>, caret: usize, anchor: Option<usize>) -> (usize, bool) {
    if let Some((s0, s1)) = selection_range(caret, anchor, chars.len()) {
        chars.drain(s0..s1);
        (s0, true)
    } else {
        (caret.min(chars.len()), false)
    }
}

pub struct TextInput {
    pub field: Field,
    value: Rc<RefCell<String>>,
    caret: Rc<Cell<usize>>,
    sel_anchor: Rc<Cell<Option<usize>>>,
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
        field.set_border(Some(style.border));
        field.set_border_hover(Some(style.border_hover));
        field.set_border_width(style.border_width);
        let (tl, tr, br, bl) = style.border_radius;
        field.set_border_radius_each(tl, tr, br, bl);
        field.set_text_size(style.text_size);
        field.set_text_anchor(TextAnchor::TopLeft { padding: style.padding });
        field.set_text_one_line(true);
        field.set_closes_popup(false);
        field.focused = false;

        let value_rc = Rc::new(RefCell::new(initial_val));
        let caret_rc = Rc::new(Cell::new(initial_caret));
        let sel_rc = Rc::new(Cell::new(None));
        let ph_rc = Rc::new(RefCell::new(initial_ph));
        let internal_clip: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        let on_change: Rc<RefCell<Option<Box<dyn FnMut(&str)>>>> = Rc::new(RefCell::new(None));
        let on_submit: Rc<RefCell<Option<Box<dyn FnMut(&str)>>>> = Rc::new(RefCell::new(None));

        sync_display(
            &mut field,
            &value_rc.borrow(),
            caret_rc.get(),
            sel_rc.get(),
            &ph_rc.borrow(),
            &style,
        );

        let v_blur = Rc::clone(&value_rc);
        let c_blur = Rc::clone(&caret_rc);
        let s_blur = Rc::clone(&sel_rc);
        let p_blur = Rc::clone(&ph_rc);
        let st_blur = style.clone();
        field.set_on_blur(move |f| {
            s_blur.set(None);
            f.set_border(Some(st_blur.border));
            sync_display(
                f,
                &v_blur.borrow(),
                c_blur.get(),
                None,
                &p_blur.borrow(),
                &st_blur,
            );
        });

        let v_click = Rc::clone(&value_rc);
        let c_click = Rc::clone(&caret_rc);
        let s_click = Rc::clone(&sel_rc);
        let p_click = Rc::clone(&ph_rc);
        let st_click = style.clone();
        field.set_on_click(move |f, lx, _ly, button| {
            if button == 1 {
                let was_focused = f.focused;
                f.set_focused(true);
                f.set_border(Some(st_click.border_focused));
                let actual_size = f.text_ref().map(|t| t.size).unwrap_or(st_click.text_size);
                let s = v_click.borrow();
                let cur_caret = if was_focused && s_click.get().is_none() {
                    Some(c_click.get())
                } else {
                    None
                };
                let idx = caret_index_from_x(
                    &s,
                    cur_caret,
                    lx,
                    st_click.padding,
                    actual_size,
                    st_click.font.as_deref(),
                );
                c_click.set(idx);
                s_click.set(Some(idx));
                sync_display(f, &s, idx, s_click.get(), &p_click.borrow(), &st_click);
            }
        });

        let v_hover = Rc::clone(&value_rc);
        let c_hover = Rc::clone(&caret_rc);
        let s_hover = Rc::clone(&sel_rc);
        let p_hover = Rc::clone(&ph_rc);
        let st_hover = style.clone();
        field.set_on_hover(move |f, lx, _ly| {
            if f.is_pressed() && f.focused {
                let actual_size = f.text_ref().map(|t| t.size).unwrap_or(st_hover.text_size);
                let s = v_hover.borrow();
                let idx = caret_index_from_x(
                    &s,
                    None,
                    lx,
                    st_hover.padding,
                    actual_size,
                    st_hover.font.as_deref(),
                );
                if c_hover.get() != idx {
                    c_hover.set(idx);
                    sync_display(f, &s, idx, s_hover.get(), &p_hover.borrow(), &st_hover);
                    return true;
                }
            }
            false
        });

        let v_key = Rc::clone(&value_rc);
        let c_key = Rc::clone(&caret_rc);
        let s_key = Rc::clone(&sel_rc);
        let p_key = Rc::clone(&ph_rc);
        let clip_key = Rc::clone(&internal_clip);
        let cb_change = Rc::clone(&on_change);
        let cb_submit = Rc::clone(&on_submit);
        let st_key = style.clone();

        field.set_on_key_event(move |f, key, mods| {
            let shift = (mods & 1) != 0;
            let ctrl = (mods & 4) != 0;

            let mut s = v_key.borrow_mut();
            let mut chars: Vec<char> = s.chars().collect();
            let mut pos = c_key.get().min(chars.len());
            let mut anchor = s_key.get();
            let mut text_modified = false;

            if ctrl {
                if let KeyEvent::Char(ch) = key {
                    match ch.to_ascii_lowercase() {
                        'a' => {
                            s_key.set(Some(0));
                            c_key.set(chars.len());
                            sync_display(f, &s, chars.len(), Some(0), &p_key.borrow(), &st_key);
                            return true;
                        }
                        'c' => {
                            if let Some((s0, s1)) = selection_range(pos, anchor, chars.len()) {
                                let selected: String = chars[s0..s1].iter().collect();
                                *clip_key.borrow_mut() = selected.clone();
                                copy_to_clipboard(&selected);
                            }
                            return true;
                        }
                        'x' => {
                            if let Some((s0, s1)) = selection_range(pos, anchor, chars.len()) {
                                let selected: String = chars[s0..s1].iter().collect();
                                *clip_key.borrow_mut() = selected.clone();
                                copy_to_clipboard(&selected);
                                chars.drain(s0..s1);
                                *s = chars.into_iter().collect();
                                c_key.set(s0);
                                s_key.set(None);
                                sync_display(f, &s, s0, None, &p_key.borrow(), &st_key);
                                if let Some(cb) = cb_change.borrow_mut().as_mut() {
                                    cb(&s);
                                }
                            }
                            return true;
                        }
                        'v' => {
                            let paste_txt = paste_from_clipboard()
                                .unwrap_or_else(|| clip_key.borrow().clone());
                            if !paste_txt.is_empty() {
                                let (new_pos, _) = delete_selection(&mut chars, pos, anchor);
                                pos = new_pos;
                                for ch_p in paste_txt.chars() {
                                    if !ch_p.is_control() {
                                        chars.insert(pos, ch_p);
                                        pos += 1;
                                    }
                                }
                                *s = chars.into_iter().collect();
                                c_key.set(pos);
                                s_key.set(None);
                                sync_display(f, &s, pos, None, &p_key.borrow(), &st_key);
                                if let Some(cb) = cb_change.borrow_mut().as_mut() {
                                    cb(&s);
                                }
                            }
                            return true;
                        }
                        _ => {}
                    }
                }
            }

            match key {
                KeyEvent::Enter => {
                    if let Some(cb) = cb_submit.borrow_mut().as_mut() {
                        cb(&s);
                    }
                    return true;
                }
                KeyEvent::Left => {
                    if shift {
                        if anchor.is_none() {
                            anchor = Some(pos);
                        }
                        if pos > 0 {
                            pos -= 1;
                        }
                    } else if let Some((s0, _)) = selection_range(pos, anchor, chars.len()) {
                        pos = s0;
                        anchor = None;
                    } else {
                        if pos > 0 {
                            pos -= 1;
                        }
                        anchor = None;
                    }
                    c_key.set(pos);
                    s_key.set(anchor);
                }
                KeyEvent::Right => {
                    if shift {
                        if anchor.is_none() {
                            anchor = Some(pos);
                        }
                        if pos < chars.len() {
                            pos += 1;
                        }
                    } else if let Some((_, s1)) = selection_range(pos, anchor, chars.len()) {
                        pos = s1;
                        anchor = None;
                    } else {
                        if pos < chars.len() {
                            pos += 1;
                        }
                        anchor = None;
                    }
                    c_key.set(pos);
                    s_key.set(anchor);
                }
                KeyEvent::Home => {
                    if shift {
                        if anchor.is_none() {
                            anchor = Some(pos);
                        }
                    } else {
                        anchor = None;
                    }
                    pos = 0;
                    c_key.set(pos);
                    s_key.set(anchor);
                }
                KeyEvent::End => {
                    if shift {
                        if anchor.is_none() {
                            anchor = Some(pos);
                        }
                    } else {
                        anchor = None;
                    }
                    pos = chars.len();
                    c_key.set(pos);
                    s_key.set(anchor);
                }
                KeyEvent::Backspace => {
                    let (new_pos, removed_sel) = delete_selection(&mut chars, pos, anchor);
                    if removed_sel {
                        pos = new_pos;
                        *s = chars.into_iter().collect();
                        c_key.set(pos);
                        s_key.set(None);
                        text_modified = true;
                    } else if pos > 0 {
                        chars.remove(pos - 1);
                        pos -= 1;
                        *s = chars.into_iter().collect();
                        c_key.set(pos);
                        s_key.set(None);
                        text_modified = true;
                    }
                }
                KeyEvent::Delete => {
                    let (new_pos, removed_sel) = delete_selection(&mut chars, pos, anchor);
                    if removed_sel {
                        pos = new_pos;
                        *s = chars.into_iter().collect();
                        c_key.set(pos);
                        s_key.set(None);
                        text_modified = true;
                    } else if pos < chars.len() {
                        chars.remove(pos);
                        *s = chars.into_iter().collect();
                        c_key.set(pos);
                        s_key.set(None);
                        text_modified = true;
                    }
                }
                KeyEvent::Char(ch) if !ch.is_control() => {
                    let (new_pos, _) = delete_selection(&mut chars, pos, anchor);
                    pos = new_pos;
                    chars.insert(pos, ch);
                    pos += 1;
                    *s = chars.into_iter().collect();
                    c_key.set(pos);
                    s_key.set(None);
                    text_modified = true;
                }
                _ => return false,
            }

            sync_display(f, &s, c_key.get(), s_key.get(), &p_key.borrow(), &st_key);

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
            sel_anchor: sel_rc,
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
        self.sel_anchor.set(None);
        sync_display(
            &mut self.field,
            &s,
            len,
            None,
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
