//! PNG → RGBA8.

use std::io::BufReader;
use std::path::Path;

pub struct DecodedPng {
    pub rgba: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

pub fn decode(path: &Path) -> Option<DecodedPng> {
    let file = std::fs::File::open(path).ok()?;
    let reader = BufReader::new(file);
    let decoder = png::Decoder::new(reader);

    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let raw = &buf[..info.buffer_size()];

    let (w, h) = (info.width as usize, info.height as usize);

    let rgba = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),

        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(w * h * 4);
            for chunk in raw.chunks(3) {
                out.extend_from_slice(chunk);
                out.push(255);
            }
            out
        }

        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity(w * h * 4);
            for &g in raw {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }

        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity(w * h * 4);
            for chunk in raw.chunks(2) {
                let (g, a) = (chunk[0], chunk[1]);
                out.extend_from_slice(&[g, g, g, a]);
            }
            out
        }

        png::ColorType::Indexed => {
            let palette = reader.info().palette.as_ref()?;
            let trns = reader.info().trns.clone();

            let mut out = Vec::with_capacity(w * h * 4);
            for &idx in raw {
                let i = (idx as usize) * 3;
                if i + 2 < palette.len() {
                    let r = palette[i];
                    let g = palette[i + 1];
                    let b = palette[i + 2];
                    let a = match &trns {
                        Some(t) => *t.get(idx as usize).unwrap_or(&255),
                        None => 255,
                    };
                    out.extend_from_slice(&[r, g, b, a]);
                } else {
                    out.extend_from_slice(&[0, 0, 0, 255]);
                }
            }
            out
        }
    };

    Some(DecodedPng {
        rgba,
        width: w,
        height: h,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_png(path: &Path, w: u32, h: u32, color: png::ColorType, data: &[u8]) {
        let file = std::fs::File::create(path).unwrap();
        let buf = std::io::BufWriter::new(file);
        let mut enc = png::Encoder::new(buf, w, h);
        enc.set_color(color);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(data).unwrap();
        writer.finish().unwrap();
    }

    #[test]
    fn decode_missing_returns_none() {
        assert!(decode(Path::new("/nonexistent/x.png")).is_none());
    }

    #[test]
    fn decode_rgba_passthrough() {
        let dir = std::env::temp_dir().join("nstk_png_test_rgba");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("a.png");
        let rgba = vec![
            255, 0, 0, 255,
            0, 255, 0, 128,
        ];
        write_png(&path, 2, 1, png::ColorType::Rgba, &rgba);

        let d = decode(&path).unwrap();
        assert_eq!((d.width, d.height), (2, 1));
        assert_eq!(d.rgba, rgba);
    }

    #[test]
    fn decode_rgb_adds_alpha() {
        let dir = std::env::temp_dir().join("nstk_png_test_rgb");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("b.png");
        let rgb = vec![255, 0, 0, 0, 255, 0];
        write_png(&path, 2, 1, png::ColorType::Rgb, &rgb);

        let d = decode(&path).unwrap();
        assert_eq!(
            d.rgba,
            vec![255, 0, 0, 255, 0, 255, 0, 255]
        );
    }

    #[test]
    fn decode_grayscale_replicates() {
        let dir = std::env::temp_dir().join("nstk_png_test_gray");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("c.png");
        let gray = vec![0u8, 128];
        write_png(&path, 2, 1, png::ColorType::Grayscale, &gray);

        let d = decode(&path).unwrap();
        assert_eq!(
            d.rgba,
            vec![0, 0, 0, 255, 128, 128, 128, 255]
        );
    }
}
