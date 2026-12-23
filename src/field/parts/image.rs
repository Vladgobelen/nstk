//! Изображение поля: ширина, высота, ARGB-пиксели.
//!
//! Одна ответственность: хранить `(w, h, Vec<u32>)` и давать
//! удобные конструкторы. Никакой загрузки PNG — это `img::ImageLoader`.
//! Никакой отрисовки — это `buffer::draw_argb_pixels` (вызывается
//! из `paint_self`).
//!
//! Вынесено из `Field` в `Option<Box<Image>>`, потому что у
//! большинства `Child` картинки нет (`None` = 8 байт вместо ~32).

/// Изображение: ARGB-пиксели построчно.
pub struct Image {
    pub w: i32,
    pub h: i32,
    pub pixels: Vec<u32>,
}

impl Image {
    /// Создать из `(w, h, pixels)`. Если размеры не совпадают
    /// с длиной `pixels` — возвращает `None`.
    pub fn new(w: i32, h: i32, pixels: Vec<u32>) -> Option<Self> {
        if w > 0 && h > 0 && pixels.len() >= (w * h) as usize {
            Some(Self { w, h, pixels })
        } else {
            None
        }
    }

    /// Пустое изображение (0×0).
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

    /// Ссылка на пиксели для `draw_argb_pixels`.
    pub fn as_pixels(&self) -> &[u32] {
        &self.pixels
    }
}

impl Default for Image {
    fn default() -> Self {
        Self::empty()
    }
}