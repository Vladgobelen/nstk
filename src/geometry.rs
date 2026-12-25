//! Прямоугольник в пиксельных координатах и расчёт скругления углов у края экрана.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    pub fn right(&self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }
}

/// Радиусы углов `(tl, tr, br, bl)` для элемента, примыкающего к краю экрана (`"top"`, `"bottom"`, `"left"`, `"right"`).
pub fn edge_corner_radii(edge: &str, r: i32) -> (i32, i32, i32, i32) {
    let r = r.max(0);
    match edge {
        "top" => (0, 0, r, r),
        "bottom" => (r, r, 0, 0),
        "left" => (0, r, r, 0),
        "right" => (r, 0, 0, r),
        _ => (0, 0, 0, 0),
    }
}
