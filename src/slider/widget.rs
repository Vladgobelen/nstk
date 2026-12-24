//! Виджет «Бегунок» (Slider) на основе `Field`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::color::Color;
use crate::field::{apply_alpha, Field, Invalidate, Theme};
use crate::geometry::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy)]
pub struct SliderStyle {
    pub track: Color,
    pub fill: Color,
    pub thumb: Color,
    pub thumb_hover: Color,
    pub thumb_pressed: Color,
    pub track_thickness: i32,
    pub track_radius: i32,
    pub thumb_size: i32,
    pub thumb_radius: i32,
    pub padding: i32,
}

impl Default for SliderStyle {
    fn default() -> Self {
        Self {
            track: Color::rgb(0x30, 0x30, 0x38),
            fill: Color::rgb(0x40, 0x80, 0xC0),
            thumb: Color::rgb(0xE0, 0xE0, 0xE0),
            thumb_hover: Color::rgb(0xFF, 0xFF, 0xFF),
            thumb_pressed: Color::rgb(0xC0, 0xC0, 0xC0),
            track_thickness: 6,
            track_radius: 3,
            thumb_size: 16,
            thumb_radius: 8,
            padding: 4,
        }
    }
}

pub struct Slider {
    pub field: Field,
    pub orientation: Orientation,
    min: f64,
    max: f64,
    step: f64,
    value: Rc<Cell<f64>>,
    on_change: Rc<RefCell<Option<Box<dyn FnMut(f64)>>>>,
    on_release: Rc<RefCell<Option<Box<dyn FnMut(f64)>>>>,
}

impl Slider {
    pub fn new(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        min: f64,
        max: f64,
        value: f64,
        step: f64,
        orientation: Orientation,
        style: SliderStyle,
    ) -> Self {
        assert!(max > min, "Slider: max must be > min");

        let mut field = Field::new(x, y, w, h);
        let value = value.clamp(min, max);
        let value_cell = Rc::new(Cell::new(value));

        let hover = Rc::new(Cell::new(false));
        let pressed = Rc::new(Cell::new(false));

        let on_change_cell: Rc<RefCell<Option<Box<dyn FnMut(f64)>>>> =
            Rc::new(RefCell::new(None));
        let on_release_cell: Rc<RefCell<Option<Box<dyn FnMut(f64)>>>> =
            Rc::new(RefCell::new(None));

        // --- on_draw: дорожка + заполнение + ползунок ---
        let draw_value = Rc::clone(&value_cell);
        let draw_hover = Rc::clone(&hover);
        let draw_pressed = Rc::clone(&pressed);
        let st = style;
        let orient = orientation;

        field.set_on_draw(move |buf, area, _theme, alpha| {
            let v = draw_value.get();
            let t = normalize(v, min, max);

            let pad = st.padding;
            let track_thick = st.track_thickness;

            match orient {
                Orientation::Horizontal => {
                    let track_y = area.y + (area.h - track_thick) / 2;
                    let track_w = (area.w - 2 * pad).max(1);
                    let track_x = area.x + pad;

                    buf.fill_rounded_rect(
                        Rect::new(track_x, track_y, track_w, track_thick),
                        (st.track_radius, st.track_radius, st.track_radius, st.track_radius),
                        apply_alpha(st.track, alpha),
                    );

                    let fill_w = (track_w as f64 * t).round() as i32;
                    if fill_w > 0 {
                        buf.fill_rounded_rect(
                            Rect::new(track_x, track_y, fill_w, track_thick),
                            (st.track_radius, st.track_radius, st.track_radius, st.track_radius),
                            apply_alpha(st.fill, alpha),
                        );
                    }

                    let thumb_x =
                        track_x + ((track_w - st.thumb_size) as f64 * t).round() as i32;
                    let thumb_y = area.y + (area.h - st.thumb_size) / 2;
                    let c = if draw_pressed.get() {
                        st.thumb_pressed
                    } else if draw_hover.get() {
                        st.thumb_hover
                    } else {
                        st.thumb
                    };
                    buf.fill_rounded_rect(
                        Rect::new(thumb_x, thumb_y, st.thumb_size, st.thumb_size),
                        (st.thumb_radius, st.thumb_radius, st.thumb_radius, st.thumb_radius),
                        apply_alpha(c, alpha),
                    );
                }
                Orientation::Vertical => {
                    let track_x = area.x + (area.w - track_thick) / 2;
                    let track_h = (area.h - 2 * pad).max(1);
                    let track_y = area.y + pad;

                    buf.fill_rounded_rect(
                        Rect::new(track_x, track_y, track_thick, track_h),
                        (st.track_radius, st.track_radius, st.track_radius, st.track_radius),
                        apply_alpha(st.track, alpha),
                    );

                    let fill_h = (track_h as f64 * t).round() as i32;
                    if fill_h > 0 {
                        buf.fill_rounded_rect(
                            Rect::new(track_x, track_y + track_h - fill_h, track_thick, fill_h),
                            (st.track_radius, st.track_radius, st.track_radius, st.track_radius),
                            apply_alpha(st.fill, alpha),
                        );
                    }

                    let thumb_y =
                        track_y + ((track_h - st.thumb_size) as f64 * (1.0 - t)).round() as i32;
                    let thumb_x = area.x + (area.w - st.thumb_size) / 2;
                    let c = if draw_pressed.get() {
                        st.thumb_pressed
                    } else if draw_hover.get() {
                        st.thumb_hover
                    } else {
                        st.thumb
                    };
                    buf.fill_rounded_rect(
                        Rect::new(thumb_x, thumb_y, st.thumb_size, st.thumb_size),
                        (st.thumb_radius, st.thumb_radius, st.thumb_radius, st.thumb_radius),
                        apply_alpha(c, alpha),
                    );
                }
            }
        });

        // --- click: вычислить значение по позиции ---
        let click_value = Rc::clone(&value_cell);
        let click_pressed = Rc::clone(&pressed);
        let click_cb = Rc::clone(&on_change_cell);
        let click_step = step;
        field.set_on_click(move |f, x, y, _button| {
            click_pressed.set(true);
            let v = position_to_value(f, x, y, orient, st, min, max);
            let snapped = snap_to_step(v, min, max, click_step);
            if (click_value.get() - snapped).abs() > f64::EPSILON {
                click_value.set(snapped);
                f.invalidate(Invalidate::SelfOnly);
                if let Some(cb) = click_cb.borrow_mut().as_mut() {
                    cb(snapped);
                }
            }
        });

        // --- on_hover: подсветка + drag при зажатой кнопке (не рвётся при выходе за край по высоте) ---
        let drag_value = Rc::clone(&value_cell);
        let hover_cell = Rc::clone(&hover);
        let drag_pressed = Rc::clone(&pressed);
        let drag_cb = Rc::clone(&on_change_cell);
        let drag_step = step;
        field.set_on_hover(move |f, x, y| {
            let mut changed = false;

            if hover_cell.get() != f.hovered {
                hover_cell.set(f.hovered);
                changed = true;
            }

            let is_down = f.is_pressed();
            if drag_pressed.get() != is_down {
                drag_pressed.set(is_down);
                changed = true;
            }

            if is_down {
                let v = position_to_value(f, x, y, orient, st, min, max);
                let snapped = snap_to_step(v, min, max, drag_step);
                if (drag_value.get() - snapped).abs() > f64::EPSILON {
                    drag_value.set(snapped);
                    f.invalidate(Invalidate::SelfOnly);
                    if let Some(cb) = drag_cb.borrow_mut().as_mut() {
                        cb(snapped);
                    }
                    changed = true;
                }
            }

            changed
        });

        // --- on_release: сброс pressed и вызов пользовательского колбэка ---
        let rel_value = Rc::clone(&value_cell);
        let rel_pressed = Rc::clone(&pressed);
        let rel_cb = Rc::clone(&on_release_cell);
        field.set_on_release(move |f, _x, _y, _button| {
            rel_pressed.set(false);
            f.invalidate(Invalidate::SelfOnly);
            if let Some(cb) = rel_cb.borrow_mut().as_mut() {
                cb(rel_value.get());
            }
        });

        Self {
            field,
            orientation,
            min,
            max,
            step,
            value: value_cell,
            on_change: on_change_cell,
            on_release: on_release_cell,
        }
    }

    pub fn value(&self) -> f64 {
        self.value.get()
    }

    pub fn set_value(&mut self, v: f64) {
        let snapped = snap_to_step(v.clamp(self.min, self.max), self.min, self.max, self.step);
        if (self.value.get() - snapped).abs() > f64::EPSILON {
            self.value.set(snapped);
            self.field.invalidate(Invalidate::SelfOnly);
            if let Some(cb) = self.on_change.borrow_mut().as_mut() {
                cb(snapped);
            }
        }
    }

    pub fn min(&self) -> f64 {
        self.min
    }

    pub fn max(&self) -> f64 {
        self.max
    }

    pub fn step(&self) -> f64 {
        self.step
    }

    pub fn set_on_change<F>(&mut self, f: F) -> &mut Self
    where
        F: FnMut(f64) + 'static,
    {
        *self.on_change.borrow_mut() = Some(Box::new(f));
        self
    }

    pub fn set_on_release<F>(&mut self, f: F) -> &mut Self
    where
        F: FnMut(f64) + 'static,
    {
        *self.on_release.borrow_mut() = Some(Box::new(f));
        self
    }

    pub fn into_field(self) -> Field {
        self.field
    }

    pub fn handle_release(
        &mut self,
        button: u8,
        cursor_x: i32,
        cursor_y: i32,
        theme: Option<&Theme>,
    ) -> bool {
        self.field.handle_release(button, cursor_x, cursor_y, theme)
    }
}

fn normalize(v: f64, min: f64, max: f64) -> f64 {
    if max <= min {
        return 0.0;
    }
    ((v - min) / (max - min)).clamp(0.0, 1.0)
}

fn snap_to_step(v: f64, min: f64, max: f64, step: f64) -> f64 {
    if step <= 0.0 {
        return v.clamp(min, max);
    }
    let snapped = min + ((v - min) / step).round() * step;
    snapped.clamp(min, max)
}

fn position_to_value(
    f: &Field,
    x: i32,
    y: i32,
    orient: Orientation,
    style: SliderStyle,
    min: f64,
    max: f64,
) -> f64 {
    let pad = style.padding;
    let thumb = style.thumb_size;
    let t = match orient {
        Orientation::Horizontal => {
            let track_w = (f.w - 2 * pad).max(1);
            let usable = (track_w - thumb).max(1) as f64;
            let rel = (x - pad - thumb / 2) as f64;
            (rel / usable).clamp(0.0, 1.0)
        }
        Orientation::Vertical => {
            let track_h = (f.h - 2 * pad).max(1);
            let usable = (track_h - thumb).max(1) as f64;
            let rel = (y - pad - thumb / 2) as f64;
            (1.0 - rel / usable).clamp(0.0, 1.0)
        }
    };
    min + t * (max - min)
}
