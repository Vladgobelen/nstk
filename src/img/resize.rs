//! Билинейный ресайз RGBA → ARGB `u32`.
//!
//! Одна ответственность: RGBA8 (`src_w × src_h`) → `Vec<u32>` ARGB
//! (`dst_w × dst_h`), построчно. Единственный алгоритм, нужный панели
//! (64×64 PNG → 22–28 px иконки).
//!
//! Здесь НЕТ:
//! - декодирования PNG (это `png.rs`);
//! - кеша (это `mod.rs::ImageLoader`);
//! - рендера в буфер (это `nstk::Field::image` + `paint_self`).

/// Алгоритм ресайза. Оставлен только `Bilinear`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Filter {
    Bilinear,
}

impl Filter {
    pub fn from_str(s: &str) -> Self {
        match s {
            "bilinear" => Filter::Bilinear,
            _ => Filter::Bilinear,
        }
    }
}

/// Ресайз RGBA-буфера (`src_w × src_h`) до (`dst_w × dst_h`).
///
/// Возвращает массив ARGB `u32` длиной `dst_w * dst_h` (построчно).
/// `src_w`, `src_h`, `dst_w`, `dst_h` должны быть > 0; иначе пустой `Vec`.
pub fn resize(
    rgba: &[u8],
    src_w: usize,
    src_h: usize,
    dst_w: usize,
    dst_h: usize,
    _filter: Filter,
) -> Vec<u32> {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 {
        return Vec::new();
    }
    if rgba.len() < src_w * src_h * 4 {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(dst_w * dst_h);
    let scale_x = src_w as f32 / dst_w as f32;
    let scale_y = src_h as f32 / dst_h as f32;

    for dy in 0..dst_h {
        for dx in 0..dst_w {
            let sx = (dx as f32 + 0.5) * scale_x - 0.5;
            let sy = (dy as f32 + 0.5) * scale_y - 0.5;

            let x0 = sx.floor() as isize;
            let y0 = sy.floor() as isize;
            let x1 = x0 + 1;
            let y1 = y0 + 1;

            let fx = sx - x0 as f32;
            let fy = sy - y0 as f32;

            let c00 = get_pixel(rgba, src_w, src_h, x0, y0);
            let c10 = get_pixel(rgba, src_w, src_h, x1, y0);
            let c01 = get_pixel(rgba, src_w, src_h, x0, y1);
            let c11 = get_pixel(rgba, src_w, src_h, x1, y1);

            let mut c = [0u8; 4];
            for k in 0..4 {
                let top = c00[k] as f32 * (1.0 - fx) + c10[k] as f32 * fx;
                let bot = c01[k] as f32 * (1.0 - fx) + c11[k] as f32 * fx;
                c[k] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
            }
            out.push(to_argb(c));
        }
    }
    out
}

fn get_pixel(rgba: &[u8], w: usize, h: usize, x: isize, y: isize) -> [u8; 4] {
    let x = x.max(0).min(w as isize - 1) as usize;
    let y = y.max(0).min(h as isize - 1) as usize;
    let i = (y * w + x) * 4;
    [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
}

fn to_argb(c: [u8; 4]) -> u32 {
    ((c[3] as u32) << 24) | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | (c[2] as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_no_change() {
        let rgba = vec![
            255, 0, 0, 255,
            0, 255, 0, 255,
            0, 0, 255, 255,
            255, 255, 255, 255,
        ];
        let out = resize(&rgba, 2, 2, 2, 2, Filter::Bilinear);
        assert_eq!(
            out,
            vec![0xFFFF0000, 0xFF00FF00, 0xFF0000FF, 0xFFFFFFFF]
        );
    }

    #[test]
    fn upscale_uniform_color() {
        let rgba = vec![10, 20, 30, 255];
        let out = resize(&rgba, 1, 1, 4, 4, Filter::Bilinear);
        assert_eq!(out.len(), 16);
        for px in &out {
            assert_eq!(*px, 0xFF0A141E);
        }
    }

    #[test]
    fn empty_src_returns_empty() {
        let out = resize(&[], 0, 0, 4, 4, Filter::Bilinear);
        assert!(out.is_empty());
    }

    #[test]
    fn short_rgba_returns_empty() {
        let rgba = vec![0u8; 3];
        let out = resize(&rgba, 2, 2, 4, 4, Filter::Bilinear);
        assert!(out.is_empty());
    }

    #[test]
    fn alpha_preserved() {
        let rgba = vec![255, 0, 0, 128];
        let out = resize(&rgba, 1, 1, 1, 1, Filter::Bilinear);
        assert_eq!(out[0], 0x80FF0000);
    }
}