//! Изображение поля: ширина, высота, ARGB-пиксели.

pub struct Image {
    pub w: i32,
    pub h: i32,
    pub pixels: Vec<u32>,
}

impl Image {
    pub fn new(w: i32, h: i32, pixels: Vec<u32>) -> Option<Self> {
        if w > 0 && h > 0 && pixels.len() >= (w * h) as usize {
            Some(Self { w, h, pixels })
        } else {
            None
        }
    }

    pub fn empty() -> Self {
        Self {
            w: 0,
            h: 0,
            pixels: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.w <= 0 || self.h <= 0 || self.pixels.is_empty()
    }
}

impl Default for Image {
    fn default() -> Self {
        Self::empty()
    }
}
