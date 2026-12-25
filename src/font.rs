//! Шрифт: FreeType с поддержкой цепочки fallback-шрифтов и ограниченным кэшем глифов.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use freetype::face::LoadFlag;
use freetype::Library;

const MAX_GLYPH_CACHE: usize = 2048;

struct FontFace {
    face: Mutex<freetype::Face>,
    cache: Mutex<HashMap<(char, u32), (GlyphMetrics, Vec<u8>)>>,
    last_size_bits: Mutex<u32>,
}

impl FontFace {
    fn open(library: &Library, path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let face = library.new_face(path, 0)?;
        Ok(Self {
            face: Mutex::new(face),
            cache: Mutex::new(HashMap::new()),
            last_size_bits: Mutex::new(0),
        })
    }

    fn has_char(&self, ch: char) -> bool {
        let face = self.face.lock().unwrap();
        face.get_char_index(ch as usize).is_some()
    }

    fn ensure_size(&self, face: &mut freetype::Face, size: f32) {
        let bits = size.to_bits();
        let mut last = self.last_size_bits.lock().unwrap();
        if *last != bits {
            let px = (size * 64.0).round() as isize;
            let _ = face.set_char_size(px, 0, 0, 0);
            *last = bits;
        }
    }

    fn rasterize(&self, ch: char, size: f32) -> (GlyphMetrics, Vec<u8>) {
        let key = (ch, size.to_bits());

        {
            let cache = self.cache.lock().unwrap();
            if let Some((m, c)) = cache.get(&key) {
                return (*m, c.clone());
            }
        }

        let mut face = self.face.lock().unwrap();
        self.ensure_size(&mut face, size);

        let (metrics, coverage) = match face.load_char(ch as usize, LoadFlag::RENDER) {
            Ok(()) => {
                let glyph = face.glyph();
                let bm = glyph.bitmap();
                let m = glyph.metrics();

                let gm = GlyphMetrics {
                    width: bm.width() as usize,
                    height: bm.rows() as usize,
                    xmin: m.horiBearingX as i32,
                    ymin: m.horiBearingY as i32,
                    advance_width: m.horiAdvance as f32 / 64.0,
                    advance_height: m.vertAdvance as f32 / 64.0,
                    bitmap_left: glyph.bitmap_left(),
                    bitmap_top: glyph.bitmap_top(),
                };
                let buf = bm.buffer().to_vec();
                (gm, buf)
            }
            Err(_) => {
                let gm = GlyphMetrics {
                    width: 0,
                    height: 0,
                    xmin: 0,
                    ymin: 0,
                    advance_width: size * 0.5,
                    advance_height: size,
                    bitmap_left: 0,
                    bitmap_top: 0,
                };
                (gm, Vec::new())
            }
        };

        let mut cache = self.cache.lock().unwrap();
        if cache.len() >= MAX_GLYPH_CACHE {
            cache.clear();
        }
        cache.insert(key, (metrics, coverage.clone()));
        (metrics, coverage)
    }

    fn line_height(&self, size: f32) -> f32 {
        let mut face = self.face.lock().unwrap();
        self.ensure_size(&mut face, size);
        match face.size_metrics() {
            Some(m) => m.height as f32 / 64.0,
            None => size * 1.2,
        }
    }

    fn ascent(&self, size: f32) -> f32 {
        let mut face = self.face.lock().unwrap();
        self.ensure_size(&mut face, size);
        match face.size_metrics() {
            Some(m) => m.ascender as f32 / 64.0,
            None => size * 0.8,
        }
    }
}

pub struct Font {
    faces: Vec<FontFace>,
}

#[derive(Clone, Copy, Debug)]
pub struct GlyphMetrics {
    pub width: usize,
    pub height: usize,
    pub xmin: i32,
    pub ymin: i32,
    pub advance_width: f32,
    pub advance_height: f32,
    pub bitmap_left: i32,
    pub bitmap_top: i32,
}

impl Font {
    pub fn load(path: &str) -> Result<Arc<Self>, Box<dyn std::error::Error>> {
        let library = Library::init()?;
        let primary = FontFace::open(&library, path)?;
        Ok(Arc::new(Self {
            faces: vec![primary],
        }))
    }

    pub fn load_with_fallbacks(
        primary_path: &str,
        fallback_paths: &[&str],
    ) -> Result<Arc<Self>, Box<dyn std::error::Error>> {
        let library = Library::init()?;
        let mut faces = vec![FontFace::open(&library, primary_path)?];
        for path in fallback_paths {
            if let Ok(fb) = FontFace::open(&library, path) {
                faces.push(fb);
            }
        }
        Ok(Arc::new(Self { faces }))
    }

    fn pick_face(&self, ch: char) -> &FontFace {
        for face in &self.faces {
            if face.has_char(ch) {
                return face;
            }
        }
        &self.faces[0]
    }

    pub fn rasterize(&self, ch: char, size: f32) -> (GlyphMetrics, Vec<u8>) {
        self.pick_face(ch).rasterize(ch, size)
    }

    pub fn rasterize_auto(&self, ch: char, size: f32) -> (GlyphMetrics, Vec<u8>, f32) {
        let face = self.pick_face(ch);
        let (m, c) = face.rasterize(ch, size);
        let ascent = face.ascent(size);
        (m, c, ascent)
    }

    pub fn has_glyph(&self, ch: char) -> bool {
        self.faces.iter().any(|f| f.has_char(ch))
    }

    pub fn text_width(&self, text: &str, size: f32) -> f32 {
        text.chars()
            .map(|ch| self.rasterize(ch, size).0.advance_width)
            .sum()
    }

    pub fn line_height(&self, size: f32) -> f32 {
        self.faces[0].line_height(size)
    }

    pub fn ascent(&self, size: f32) -> f32 {
        self.faces[0].ascent(size)
    }
}
