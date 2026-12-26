//! Приватная утилита: нарисовать «тело» поля (фон/изображение/рамка/текст)
//! в заданный буфер. Не рисует детей.

use crate::buffer::PixelBuffer;
use crate::color::Color;
use crate::geometry::Rect;

use super::super::parts::{BorderStyle, Image, Text};
use super::super::text;
use super::super::{apply_alpha, TextAnchor, Theme};

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_self(
    buf: &mut PixelBuffer,
    local: Rect,
    theme: &Theme,
    alpha: f32,
    bg_color: Option<Color>,
    bg_hover: Option<Color>,
    bg_pressed: Option<Color>,
    pressed: bool,
    hovered: bool,
    border: Option<&BorderStyle>,
    image: Option<&Image>,
    text: Option<&Text>,
    on_draw: Option<&dyn Fn(&mut PixelBuffer, Rect, &Theme, f32)>,
) {
    let bg_radius = border
        .map(|b| b.radius_i32())
        .unwrap_or((0, 0, 0, 0));

    let bg = if pressed {
        bg_pressed.unwrap_or(bg_color.unwrap_or(theme.bg))
    } else if hovered {
        bg_hover.unwrap_or(bg_color.unwrap_or(theme.bg))
    } else {
        bg_color.unwrap_or(theme.bg)
    };
    buf.fill_rounded_rect(local, bg_radius, apply_alpha(bg, alpha));

    if let Some(draw) = on_draw {
        draw(buf, local, theme, alpha);
    }

    if let Some(img) = image {
        if !img.is_empty() {
            let ix = local.x + (local.w - img.w) / 2;
            let iy = local.y + (local.h - img.h) / 2;
            buf.draw_argb_pixels(ix, iy, img.w, img.h, &img.pixels);
        }
    }

    if let Some(t) = text {
        if !t.is_empty() {
            if t.one_line {
                let pad = match t.anchor {
                    TextAnchor::TopLeft { padding }
                    | TextAnchor::CenterTop { padding }
                    | TextAnchor::CenterBottom { padding } => padding.max(0),
                    TextAnchor::Center { .. } => 0,
                };
                let max_w = (local.w - 2 * pad).max(1);
                let max_h = (local.h - 2 * pad).max(1);

                let size = if t.size <= 0.0 {
                    text::fit_size_one_line(&t.content, max_w, max_h, &theme.font, theme.font_size)
                } else {
                    t.size
                };

                let tw = theme.font.text_width(&t.content, size).round() as i32;
                let ascent = theme.font.ascent(size).round() as i32;
                let th = theme.font.line_height(size).round() as i32;

                let x = match t.anchor {
                    TextAnchor::TopLeft { .. } => local.x + pad,
                    TextAnchor::CenterTop { .. }
                    | TextAnchor::CenterBottom { .. }
                    | TextAnchor::Center { .. } => local.x + (local.w - tw) / 2,
                };
                let y = match t.anchor {
                    TextAnchor::CenterTop { .. } => local.y + pad,
                    TextAnchor::CenterBottom { .. } => (local.y + local.h - pad - th).max(local.y),
                    TextAnchor::TopLeft { .. } | TextAnchor::Center { .. } => {
                        let mut min_top = i32::MAX;
                        let mut max_bot = i32::MIN;
                        for ch in t.content.chars() {
                            if ch.is_whitespace() {
                                continue;
                            }
                            let (m, _, g_asc) = theme.font.rasterize_auto(ch, size);
                            if m.height > 0 {
                                let g_ascent = g_asc.round() as i32;
                                let top = g_ascent - m.bitmap_top;
                                let bot = top + m.height as i32;
                                if top < min_top {
                                    min_top = top;
                                }
                                if bot > max_bot {
                                    max_bot = bot;
                                }
                            }
                        }
                        if min_top <= max_bot {
                            local.y + (local.h - (max_bot - min_top)) / 2 - min_top
                        } else {
                            let cap_h = (ascent as f32 * 0.72).round() as i32;
                            local.y + (local.h + cap_h) / 2 - ascent
                        }
                    }
                };

                buf.draw_text(x, y, &t.content, apply_alpha(t.color, alpha), size, &theme.font);
            } else {
                let size = if t.fit || t.size <= 0.0 {
                    text::fit_size(&t.content, local, t.fit_padding.max(2), &theme.font, theme.font_size)
                } else {
                    t.size
                };
                text::render_text(
                    buf, local, &t.content, t.anchor, size, t.color, &theme.font, alpha,
                );
            }
        }
    }

    if let Some(b) = border {
        if let Some(color) = b.resolve_color(pressed, hovered) {
            buf.draw_rounded_border(
                local,
                b.radius_i32(),
                b.width as i32,
                apply_alpha(color, alpha),
            );
        }
    }
}
