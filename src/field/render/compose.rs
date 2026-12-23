//! `compose` — нарисовать себя и детей в СВОЙ буфер (Root/Popup).

use std::rc::Rc;

use super::paint::paint_self;
use super::super::parts::{BorderStyle, Image, Text};
use super::super::{apply_alpha, DrawFn, Field, Theme};
use crate::color::Color;
use crate::geometry::Rect;

struct PaintSnapshot<'a> {
    visible: bool,
    kind_has_window: bool,
    alpha: f32,
    w: i32,
    h: i32,
    clip_hole: Option<Rect>,
    bg_color: Option<Color>,
    bg_hover: Option<Color>,
    bg_pressed: Option<Color>,
    pressed: bool,
    hovered: bool,
    border: Option<&'a BorderStyle>,
    image: Option<&'a Image>,
    text: Option<&'a Text>,
    on_draw: Option<Rc<DrawFn>>,
}

impl Field {
    pub fn compose(&mut self, theme: &Theme) {
        self.compose_with_alpha(theme, 1.0);
    }

    pub fn compose_with_alpha(&mut self, theme: &Theme, parent_alpha: f32) {
        let alpha = if self.alpha_isolate {
            self.alpha.clamp(0.0, 1.0)
        } else {
            (parent_alpha * self.alpha).clamp(0.0, 1.0)
        };

        let snap = PaintSnapshot {
            visible: self.visible,
            kind_has_window: self.kind.has_window(),
            alpha,
            w: self.w,
            h: self.h,
            clip_hole: self.clip_hole,
            bg_color: self.bg_color,
            bg_hover: self.bg_hover,
            bg_pressed: self.bg_pressed,
            pressed: self.pressed,
            hovered: self.hovered,
            border: self.border.as_deref(),
            image: self.image.as_deref(),
            text: self.text.as_deref(),
            on_draw: self.callbacks.as_ref().and_then(|c| c.on_draw.clone()),
        };

        if !snap.visible || !snap.kind_has_window || snap.alpha <= 0.0 {
            return;
        }

        let (buf, children) = match self.window.as_mut() {
            Some(ws) => (&mut ws.buf, &mut self.children),
            None => return,
        };

        let local = Rect::new(0, 0, snap.w, snap.h);

        // Если задан clip_hole и нет сложной рамки/текста на самом корне — заливаем только 4 полосы вокруг выреза
        if let (Some(hole), None, None, None, None) = (
            snap.clip_hole,
            snap.border,
            snap.image,
            snap.text,
            snap.on_draw.as_ref(),
        ) {
            let bg = if snap.pressed {
                snap.bg_pressed.unwrap_or(snap.bg_color.unwrap_or(theme.bg))
            } else if snap.hovered {
                snap.bg_hover.unwrap_or(snap.bg_color.unwrap_or(theme.bg))
            } else {
                snap.bg_color.unwrap_or(theme.bg)
            };
            let c = apply_alpha(bg, snap.alpha);
            let hx0 = hole.x.clamp(0, snap.w);
            let hy0 = hole.y.clamp(0, snap.h);
            let hx1 = hole.right().clamp(0, snap.w);
            let hy1 = hole.bottom().clamp(0, snap.h);

            if hy0 > 0 {
                buf.fill_rect(Rect::new(0, 0, snap.w, hy0), c);
            }
            if hy1 < snap.h {
                buf.fill_rect(Rect::new(0, hy1, snap.w, snap.h - hy1), c);
            }
            if hx0 > 0 && hy1 > hy0 {
                buf.fill_rect(Rect::new(0, hy0, hx0, hy1 - hy0), c);
            }
            if hx1 < snap.w && hy1 > hy0 {
                buf.fill_rect(Rect::new(hx1, hy0, snap.w - hx1, hy1 - hy0), c);
            }
        } else {
            paint_self(
                buf,
                local,
                theme,
                snap.alpha,
                snap.bg_color,
                snap.bg_hover,
                snap.bg_pressed,
                snap.pressed,
                snap.hovered,
                snap.border,
                snap.image,
                snap.text,
                snap.on_draw.as_deref(),
            );
        }

        let order = children_by_layer_asc(children);
        for i in order {
            let child = &children[i];
            child.draw_into(buf, child.x, child.y, snap.alpha, theme);
        }
    }
}

fn children_by_layer_asc(children: &[Box<Field>]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..children.len()).collect();
    order.sort_by(|&a, &b| {
        let la = children[a].layer;
        let lb = children[b].layer;
        la.cmp(&lb).then(a.cmp(&b))
    });
    order
}
