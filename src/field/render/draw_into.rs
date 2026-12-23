//! `draw_into` — нарисовать себя и детей в чужой буфер.

use super::paint::paint_self;
use super::super::{Field, Theme};
use crate::buffer::PixelBuffer;
use crate::geometry::Rect;

impl Field {
    pub fn draw_into(
        &self,
        buf: &mut PixelBuffer,
        abs_x: i32,
        abs_y: i32,
        parent_alpha: f32,
        theme: &Theme,
    ) {
        if !self.visible {
            return;
        }

        let (abs_x, abs_y) = if self.clamp_to_screen {
            match self.x11.as_ref() {
                Some(x11) => {
                    let (sw, sh) = x11.screen_size();
                    let sw = sw as i32;
                    let sh = sh as i32;

                    let max_x = (sw - self.w).max(0);
                    let max_y = (sh - self.h).max(0);
                    let nx = abs_x.clamp(0, max_x);
                    let ny = abs_y.clamp(0, max_y);
                    (nx, ny)
                }
                None => (abs_x, abs_y),
            }
        } else {
            (abs_x, abs_y)
        };

        let alpha = if self.alpha_isolate {
            self.alpha.clamp(0.0, 1.0)
        } else {
            (parent_alpha * self.alpha).clamp(0.0, 1.0)
        };
        if alpha <= 0.0 {
            return;
        }

        let local = Rect::new(abs_x, abs_y, self.w, self.h);

        let on_draw = self.callbacks.as_ref().and_then(|c| c.on_draw.as_deref());

        paint_self(
            buf,
            local,
            theme,
            alpha,
            self.bg_color,
            self.bg_hover,
            self.bg_pressed,
            self.pressed,
            self.hovered,
            self.border.as_deref(),
            self.image.as_deref(),
            self.text.as_deref(),
            on_draw,
        );

        for &i in &children_by_layer_asc(&self.children) {
            let child = &self.children[i];
            child.draw_into(
                buf,
                abs_x + child.x,
                abs_y + child.y,
                alpha,
                theme,
            );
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