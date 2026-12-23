//! TGA → RGBA8.
//!
//! Поддерживает:
//! - image_type 2 (uncompressed true-color);
//! - image_type 10 (RLE true-color);
//! - 24-bit (RGB) и 32-bit (RGBA);
//! - origin: bottom-left (по умолчанию) и top-left (бит 5 дескриптора);
//! - color map / image ID (пропускаются).
//!
//! Не поддерживает (намеренно):
//! - image_type 1/9 (color-mapped) — WoW-аддоны не используют;
//! - image_type 3/11 (grayscale) — WoW-аддоны не используют;
//! - 16-bit — WoW-аддоны не используют;
//! - interleaved — WoW-аддоны не используют.
//!
//! Одна ответственность: TGA-файл → `(rgba, width, height)`.
//! Ресайз — `img::resize`, кеш — `img::ImageLoader`.

use std::io::Read;
use std::path::Path;

pub struct DecodedTga {
    pub rgba: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

pub fn decode(path: &Path) -> Option<DecodedTga> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut header = [0u8; 18];
    file.read_exact(&mut header).ok()?;

    // --- Заголовок (18 байт) ---
    let id_len = header[0] as usize;
    let cmap_type = header[1];
    let image_type = header[2];
    let cmap_first = u16::from_le_bytes([header[3], header[4]]) as usize;
    let cmap_len = u16::from_le_bytes([header[5], header[6]]) as usize;
    let cmap_entry_bits = header[7] as usize;
    let width = u16::from_le_bytes([header[12], header[13]]) as usize;
    let height = u16::from_le_bytes([header[14], header[15]]) as usize;
    let bpp = header[16] as usize;
    let descriptor = header[17];

    if width == 0 || height == 0 {
        return None;
    }
    if image_type != 2 && image_type != 10 {
        // 2 = uncompressed true-color, 10 = RLE true-color.
        return None;
    }
    if bpp != 24 && bpp != 32 {
        return None;
    }
    let pixel_size = bpp / 8;
    let _ = cmap_first; // не используем (color map не поддерживаем)

    // --- Color map (пропускаем, если есть) ---
    if cmap_type != 0 && cmap_len > 0 && cmap_entry_bits > 0 {
        let cmap_size = cmap_len * (cmap_entry_bits / 8);
        if cmap_size > 0 {
            let mut skip = vec![0u8; cmap_size];
            file.read_exact(&mut skip).ok()?;
        }
    }

    // --- Image ID (пропускаем) ---
    if id_len > 0 {
        let mut skip = vec![0u8; id_len];
        file.read_exact(&mut skip).ok()?;
    }

    // --- Пиксельные данные ---
    let total_pixels = width * height;
    let raw: Vec<u8> = match image_type {
        2 => {
            // Uncompressed: `width * height` пикселей по `pixel_size` байт.
            let mut buf = vec![0u8; total_pixels * pixel_size];
            file.read_exact(&mut buf).ok()?;
            buf
        }
        10 => {
            // RLE: пакеты (1 байт header + N пикселей).
            let mut buf = Vec::with_capacity(total_pixels * pixel_size);
            let mut read = 0usize;
            while read < total_pixels {
                let mut packet = [0u8; 1];
                file.read_exact(&mut packet).ok()?;
                let header_byte = packet[0];
                let count = (header_byte & 0x7F) as usize + 1;
                if header_byte & 0x80 != 0 {
                    // RLE: один пиксель повторяется `count` раз.
                    let mut px = vec![0u8; pixel_size];
                    file.read_exact(&mut px).ok()?;
                    for _ in 0..count {
                        if read >= total_pixels {
                            break;
                        }
                        buf.extend_from_slice(&px);
                        read += 1;
                    }
                } else {
                    // Raw: `count` пикселей подряд.
                    let n = count.min(total_pixels - read);
                    let mut bytes = vec![0u8; n * pixel_size];
                    file.read_exact(&mut bytes).ok()?;
                    buf.extend_from_slice(&bytes);
                    read += n;
                }
            }
            buf
        }
        _ => return None,
    };

    // --- BGR(A) → RGBA + flip (если bottom-left) ---
    let top_left = descriptor & 0x20 != 0;
    let mut rgba = vec![0u8; total_pixels * 4];
    for y in 0..height {
        let src_y = if top_left { y } else { height - 1 - y };
        for x in 0..width {
            let src = (src_y * width + x) * pixel_size;
            let dst = (y * width + x) * 4;
            rgba[dst] = raw[src + 2]; // R
            rgba[dst + 1] = raw[src + 1]; // G
            rgba[dst + 2] = raw[src]; // B
            rgba[dst + 3] = if pixel_size == 4 { raw[src + 3] } else { 255 };
        }
    }

    Some(DecodedTga {
        rgba,
        width,
        height,
    })
}