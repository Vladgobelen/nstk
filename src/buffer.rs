//! Пиксельный буфер ARGB (u32) и его shared-обёртка.

use std::sync::{Arc, Mutex};

use crate::color::Color;
use crate::font::Font;
use crate::geometry::Rect;

pub type SharedBuffer = Arc<Mutex<PixelBuffer>>;

#[derive(Clone)]
pub struct PixelBuffer {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u32>,
}

impl PixelBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0; (width * height) as usize],
        }
    }

    pub fn new_shared(width: u32, height: u32) -> SharedBuffer {
        Arc::new(Mutex::new(Self::new(width, height)))
    }

    pub fn fill_rect(&mut self, area: Rect, color: Color) {
        let x0 = area.x.max(0) as u32;
        let y0 = area.y.max(0) as u32;
        let x1 = (area.right().max(0) as u32).min(self.width);
        let y1 = (area.bottom().max(0) as u32).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        if color.a() == 255 {
            for y in y0..y1 {
                let row = (y * self.width) as usize;
                for x in x0..x1 {
                    self.data[row + x as usize] = color.0;
                }
            }
        } else {
            for y in y0..y1 {
                for x in x0..x1 {
                    self.put_pixel(x as i32, y as i32, color);
                }
            }
        }
    }

    pub fn fill_rounded_rect(&mut self, area: Rect, radii: (i32, i32, i32, i32), color: Color) {
        let (tl, tr, br, bl) = radii;
        if tl <= 0 && tr <= 0 && br <= 0 && bl <= 0 {
            self.fill_rect(area, color);
            return;
        }

        let x0 = area.x.max(0) as u32;
        let y0 = area.y.max(0) as u32;
        let x1 = (area.right().max(0) as u32).min(self.width);
        let y1 = (area.bottom().max(0) as u32).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        let opaque = color.a() == 255;

        for y in y0..y1 {
            for x in x0..x1 {
                let px = x as i32;
                let py = y as i32;
                if self.is_inside_rounded(px, py, area, radii) {
                    if opaque {
                        let row = (y * self.width) as usize;
                        self.data[row + x as usize] = color.0;
                    } else {
                        self.put_pixel(px, py, color);
                    }
                }
            }
        }
    }

    pub fn draw_rounded_border(&mut self, area: Rect, radii: (i32, i32, i32, i32), width: i32, color: Color) {
        let w = width.max(1);

        let inner = Rect::new(
            area.x + w,
            area.y + w,
            (area.w - 2 * w).max(0),
            (area.h - 2 * w).max(0),
        );

        let inner_radii = (
            (radii.0 - w).max(0),
            (radii.1 - w).max(0),
            (radii.2 - w).max(0),
            (radii.3 - w).max(0),
        );

        let x0 = area.x.max(0) as u32;
        let y0 = area.y.max(0) as u32;
        let x1 = (area.right().max(0) as u32).min(self.width);
        let y1 = (area.bottom().max(0) as u32).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        let opaque = color.a() == 255;

        for y in y0..y1 {
            for x in x0..x1 {
                let px = x as i32;
                let py = y as i32;
                if self.is_inside_rounded(px, py, area, radii) {
                    if !self.is_inside_rounded(px, py, inner, inner_radii) {
                        if opaque {
                            let row = (y * self.width) as usize;
                            self.data[row + x as usize] = color.0;
                        } else {
                            self.put_pixel(px, py, color);
                        }
                    }
                }
            }
        }
    }

    fn is_inside_rounded(&self, px: i32, py: i32, area: Rect, radii: (i32, i32, i32, i32)) -> bool {
        if px < area.x || px >= area.right() || py < area.y || py >= area.bottom() {
            return false;
        }
        let (tl, tr, br, bl) = radii;

        let cx_px = px as f32 + 0.5;
        let cy_px = py as f32 + 0.5;

        if px < area.x + tl && py < area.y + tl {
            let cx = area.x as f32 + tl as f32;
            let cy = area.y as f32 + tl as f32;
            return (cx_px - cx).powi(2) + (cy_px - cy).powi(2) <= (tl as f32).powi(2);
        }
        if px >= area.right() - tr && py < area.y + tr {
            let cx = area.right() as f32 - tr as f32;
            let cy = area.y as f32 + tr as f32;
            return (cx_px - cx).powi(2) + (cy_px - cy).powi(2) <= (tr as f32).powi(2);
        }
        if px >= area.right() - br && py >= area.bottom() - br {
            let cx = area.right() as f32 - br as f32;
            let cy = area.bottom() as f32 - br as f32;
            return (cx_px - cx).powi(2) + (cy_px - cy).powi(2) <= (br as f32).powi(2);
        }
        if px < area.x + bl && py >= area.bottom() - bl {
            let cx = area.x as f32 + bl as f32;
            let cy = area.bottom() as f32 - bl as f32;
            return (cx_px - cx).powi(2) + (cy_px - cy).powi(2) <= (bl as f32).powi(2);
        }
        true
    }

    pub fn draw_argb_pixels(&mut self, x: i32, y: i32, w: i32, h: i32, pixels: &[u32]) {
        if w <= 0 || h <= 0 || pixels.len() < (w * h) as usize {
            return;
        }
        for dy in 0..h {
            for dx in 0..w {
                let px = pixels[(dy * w + dx) as usize];
                if (px >> 24) & 0xFF == 0 {
                    continue;
                }
                self.put_pixel(x + dx, y + dy, Color(px));
            }
        }
    }

    pub fn draw_text(
        &mut self,
        x: i32,
        y: i32,
        text: &str,
        color: Color,
        size: f32,
        font: &Font,
    ) {
        let ascent = font.ascent(size).round() as i32;
        let mut cursor_x = x as f32;

        let debug = std::env::var("NSTK_DEBUG_TEXT").is_ok();
        if debug {
            eprintln!(
                "[draw_text] text={:?} size={} pos=({},{}) ascent={} chars={}",
                text, size, x, y, ascent, text.chars().count()
            );
        }

        for ch in text.chars() {
            let (metrics, coverage, _glyph_ascent) = font.rasterize_auto(ch, size);

            let gx = cursor_x.round() as i32 + metrics.bitmap_left;
            let gy = y + ascent - metrics.bitmap_top;

            if debug {
                let nonzero = coverage.iter().filter(|&&c| c > 0).count();
                eprintln!(
                    "[draw_text]   char=U+{:04X} {:?} metrics: w={} h={} bl={} bt={} adv={:.2} | nonzero_cov={} | gx={} gy={}",
                    ch as u32, ch,
                    metrics.width, metrics.height,
                    metrics.bitmap_left, metrics.bitmap_top,
                    metrics.advance_width,
                    nonzero, gx, gy
                );
            }

            for cy in 0..metrics.height {
                for cx in 0..metrics.width {
                    let cov = coverage[cy * metrics.width + cx];
                    if cov == 0 {
                        continue;
                    }
                    let alpha = (cov as u32 * color.a() as u32) / 255;
                    if alpha == 0 {
                        continue;
                    }
                    let c = Color((alpha << 24) | (color.0 & 0x00FFFFFF));
                    self.put_pixel(gx + cx as i32, gy + cy as i32, c);
                }
            }
            cursor_x += metrics.advance_width;
        }
    }

    fn put_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = (y as u32 * self.width + x as u32) as usize;
        let a = color.a();
        if a == 255 {
            self.data[idx] = color.0;
        } else if a > 0 {
            let dst = self.data[idx];
            let da = ((dst >> 24) & 0xFF) as u32;
            let dr = (dst >> 16) & 0xFF;
            let dg = (dst >> 8) & 0xFF;
            let db = dst & 0xFF;
            let sr = color.r() as u32;
            let sg = color.g() as u32;
            let sb = color.b() as u32;
            let aa = a as u32;
            let out_a = aa + da * (255 - aa) / 255;
            let out_r = (sr * aa + dr * (255 - aa)) / 255;
            let out_g = (sg * aa + dg * (255 - aa)) / 255;
            let out_b = (sb * aa + db * (255 - aa)) / 255;
            self.data[idx] = (out_a << 24) | (out_r << 16) | (out_g << 8) | out_b;
        }
    }
}
