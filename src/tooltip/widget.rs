//! Виджет «Всплывающая подсказка» (`Tooltip`) поверх `Field` (`WindowType::Tooltip`).

use std::rc::Rc;

use crate::color::Color;
use crate::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use crate::geometry::Rect;
use crate::popup_window::PopupPlacement;
use crate::x11::window::WindowType;
use crate::x11::X11Backend;

#[derive(Clone, Copy)]
pub struct TooltipStyle {
    pub bg: Color,
    pub border: Color,
    pub border_width: i32,
    pub radius: (i32, i32, i32, i32),
    pub text_color: Color,
    pub font_size: f32,
    pub padding: i32,
    pub min_width: i32,
    pub max_width: i32,
}

impl Default for TooltipStyle {
    fn default() -> Self {
        Self {
            bg: Color::rgb(0x1C, 0x1E, 0x28),
            border: Color::rgb(0x52, 0x58, 0x70),
            border_width: 1,
            radius: (5, 5, 5, 5),
            text_color: Color::rgb(0xF0, 0xF2, 0xFA),
            font_size: 11.5,
            padding: 8,
            min_width: 60,
            max_width: 560,
        }
    }
}

pub struct Tooltip {
    pub field: Field,
    style: TooltipStyle,
    text: String,
    anchor_rect: Option<Rect>,
    visible: bool,
}

impl Tooltip {
    pub fn new(
        x11: Rc<X11Backend>,
        style: TooltipStyle,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (sw, sh) = x11.screen_size();
        let screen_rect = Rect::new(0, 0, sw as i32, sh as i32);

        let mut field = Field::window_with_type(
            x11,
            WindowType::Tooltip,
            false,
            0,
            0,
            style.min_width.max(1) as u16,
            24,
        )?;

        field.set_clamp_to_screen(true);
        field.set_bounds(Some(screen_rect));
        field.set_on_draw(move |buf, area, _theme, alpha| {
            buf.fill_rounded_rect(area, style.radius, apply_alpha(style.bg, alpha));
            if style.border_width > 0 {
                buf.draw_rounded_border(
                    area,
                    style.radius,
                    style.border_width,
                    apply_alpha(style.border, alpha),
                );
            }
        });
        field.set_text_anchor(TextAnchor::TopLeft {
            padding: style.padding,
        });
        field.set_text_size(style.font_size);
        field.set_text_color(style.text_color);

        Ok(Self {
            field,
            style,
            text: String::new(),
            anchor_rect: None,
            visible: false,
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn window_id(&self) -> Option<u32> {
        self.field.window_id()
    }

    fn measure(&self, text: &str, theme: &Theme) -> (i32, i32) {
        let pad = self.style.padding;
        let mut max_w = 0.0f32;
        let mut line_count = 0i32;
        for line in text.split('\n') {
            line_count += 1;
            let w = theme.font.text_width(line, self.style.font_size);
            if w > max_w {
                max_w = w;
            }
        }
        let line_h = theme.font.line_height(self.style.font_size).ceil() as i32;
        let w = (max_w.ceil() as i32 + pad * 2)
            .clamp(self.style.min_width, self.style.max_width);
        let h = (line_count.max(1) * line_h + pad * 2).max(20);
        (w, h)
    }

    /// Показать тултип, привязанный к прямоугольнику объекта `anchor` (в экранных координатах).
    /// Пока `anchor` и `text` не меняются, повторные вызовы не делают ни одного X11-запроса.
    pub fn show_near(
        &mut self,
        anchor: Rect,
        placement: PopupPlacement,
        gap: i32,
        text: impl Into<String>,
        theme: &Theme,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let text = text.into();
        if text.is_empty() {
            self.hide();
            return Ok(());
        }

        if self.visible && self.anchor_rect == Some(anchor) && self.text == text {
            return Ok(());
        }

        let (w, h) = self.measure(&text, theme);
        let (raw_x, raw_y) = match placement {
            PopupPlacement::Top => (anchor.x + (anchor.w - w) / 2, anchor.y - h - gap),
            PopupPlacement::Bottom => (anchor.x + (anchor.w - w) / 2, anchor.bottom() + gap),
            PopupPlacement::Left => (anchor.x - w - gap, anchor.y + (anchor.h - h) / 2),
            PopupPlacement::Right => (anchor.right() + gap, anchor.y + (anchor.h - h) / 2),
        };

        self.anchor_rect = Some(anchor);
        self.show_at(raw_x, raw_y, text, theme)
    }

    /// Показать (или переместить/обновить) тултип с текстом `text` около точки `(x, y)`.
    pub fn show_at(
        &mut self,
        x: i32,
        y: i32,
        text: impl Into<String>,
        theme: &Theme,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let text = text.into();
        if text.is_empty() {
            self.hide();
            return Ok(());
        }

        let (w, h) = self.measure(&text, theme);

        let (sw, sh) = self
            .field
            .x11()
            .map(|b| b.screen_size())
            .unwrap_or((1920, 1080));
        let cx = x.clamp(2, (sw as i32 - w - 2).max(2));
        let cy = y.clamp(2, (sh as i32 - h - 2).max(2));

        let text_changed = self.text != text;
        let geom_changed =
            self.field.x != cx || self.field.y != cy || self.field.w != w || self.field.h != h;

        if self.visible && !text_changed && !geom_changed {
            return Ok(());
        }

        if text_changed {
            self.text = text.clone();
            self.field.set_text(text);
        }

        if geom_changed {
            self.field.set_position(cx, cy);
            self.field.set_size(w, h);
            self.field.apply_geometry()?;
        }

        if text_changed || geom_changed || !self.visible {
            self.field.layout(Rect::new(0, 0, w, h));
            self.field.invalidate(Invalidate::Recursive);
            self.field.render(theme);
            self.field.clear_dirty();
        }

        if !self.visible {
            self.field.show()?;
            self.visible = true;
        }
        let _ = self.field.raise();

        Ok(())
    }

    pub fn hide(&mut self) {
        self.anchor_rect = None;
        if self.visible {
            let _ = self.field.hide();
            self.visible = false;
        }
    }

    pub fn render_if_dirty(&mut self, theme: &Theme) {
        if self.visible && self.field.is_dirty() {
            self.field.render(theme);
            self.field.clear_dirty();
        }
    }
}

impl Drop for Tooltip {
    fn drop(&mut self) {
        self.hide();
    }
}
