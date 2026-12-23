//! Загрузка изображений: путь к PNG/TGA → ARGB-пиксели.

pub mod png;
pub mod resize;
pub mod tga;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

pub use resize::Filter;

/// Глобальный `ImageLoader` (общий кеш на процесс).
pub fn global() -> Arc<ImageLoader> {
    static GLOBAL: OnceLock<Arc<ImageLoader>> = OnceLock::new();
    GLOBAL
        .get_or_init(|| Arc::new(ImageLoader::new()))
        .clone()
}

/// Загрузчик картинок (PNG/TGA) с ресайзом и кешем.
pub struct ImageLoader {
    cache: Mutex<HashMap<(PathBuf, u32, Filter, u128), Vec<u32>>>,
}

impl ImageLoader {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Загрузить картинку по пути и отресайзить до `size × size`.
    pub fn load(&self, path: &Path, size: u32, filter: Filter) -> Option<Vec<u32>> {
        let mtime = file_mtime(path)?;
        let key = (path.to_path_buf(), size, filter, mtime);
        if let Some(pixels) = self.cache.lock().unwrap().get(&key) {
            return Some(pixels.clone());
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        let (src_rgba, src_w, src_h) = match ext.as_str() {
            "tga" => {
                let d = tga::decode(path)?;
                (d.rgba, d.width, d.height)
            }
            _ => {
                let d = png::decode(path)?;
                (d.rgba, d.width, d.height)
            }
        };

        let out = resize::resize(
            &src_rgba,
            src_w,
            src_h,
            size as usize,
            size as usize,
            filter,
        );

        self.cache.lock().unwrap().insert(key, out.clone());
        Some(out)
    }

    pub fn clear_cache(&self) {
        self.cache.lock().unwrap().clear();
    }

    pub fn cache_len(&self) -> usize {
        self.cache.lock().unwrap().len()
    }
}

impl Default for ImageLoader {
    fn default() -> Self {
        Self::new()
    }
}

fn file_mtime(path: &Path) -> Option<u128> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta.modified().ok()?;
    let dur = mtime.duration_since(std::time::SystemTime::UNIX_EPOCH).ok()?;
    Some(dur.as_nanos())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_png(path: &Path, w: u32, h: u32, rgba: &[u8]) {
        let file = std::fs::File::create(path).unwrap();
        let buf = std::io::BufWriter::new(file);
        let mut enc = ::png::Encoder::new(buf, w, h);
        enc.set_color(::png::ColorType::Rgba);
        enc.set_depth(::png::BitDepth::Eight);
        let mut w = enc.write_header().unwrap();
        w.write_image_data(rgba).unwrap();
        w.finish().unwrap();
    }

    #[test]
    fn load_missing_returns_none() {
        let loader = ImageLoader::new();
        assert!(loader.load(Path::new("/nonexistent/x.png"), 16, Filter::Bilinear).is_none());
    }

    #[test]
    fn load_and_resize_png() {
        let dir = std::env::temp_dir().join("nstk_img_test_load_and_resize");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("a.png");
        let rgba = vec![
            255, 0, 0, 255,
            0, 255, 0, 255,
            0, 0, 255, 255,
            255, 255, 255, 255,
        ];
        write_png(&path, 2, 2, &rgba);

        let loader = ImageLoader::new();
        let out = loader.load(&path, 2, Filter::Bilinear).unwrap();
        assert_eq!(out.len(), 4);
        assert_eq!(out[0], 0xFFFF0000);
        assert_eq!(out[3], 0xFFFFFFFF);
    }

    #[test]
    fn cache_hit_after_load() {
        let dir = std::env::temp_dir().join("nstk_img_test_cache_hit");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("b.png");
        let rgba = vec![255u8; 4];
        write_png(&path, 1, 1, &rgba);

        let loader = ImageLoader::new();
        assert_eq!(loader.cache_len(), 0);
        let _ = loader.load(&path, 1, Filter::Bilinear).unwrap();
        assert_eq!(loader.cache_len(), 1);
        let _ = loader.load(&path, 1, Filter::Bilinear).unwrap();
        assert_eq!(loader.cache_len(), 1);
        let _ = loader.load(&path, 2, Filter::Bilinear).unwrap();
        assert_eq!(loader.cache_len(), 2);
    }

    #[test]
    fn load_uncompressed_24bit_tga() {
        let dir = std::env::temp_dir().join("nstk_img_test_tga_24");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("c.tga");

        let mut data = Vec::new();
        data.extend_from_slice(&[0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        data.extend_from_slice(&[2, 0, 2, 0]);
        data.push(24);
        data.push(0x20);
        data.extend_from_slice(&[0, 0, 255]);
        data.extend_from_slice(&[0, 255, 0]);
        data.extend_from_slice(&[255, 0, 0]);
        data.extend_from_slice(&[255, 255, 255]);

        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(&data).unwrap();

        let loader = ImageLoader::new();
        let out = loader.load(&path, 2, Filter::Bilinear).unwrap();
        assert_eq!(out.len(), 4);
        assert_eq!(out[0], 0xFFFF0000);
        assert_eq!(out[1], 0xFF00FF00);
        assert_eq!(out[2], 0xFF0000FF);
        assert_eq!(out[3], 0xFFFFFFFF);
    }
}
