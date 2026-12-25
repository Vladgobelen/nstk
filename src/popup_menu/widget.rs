//! Виджет "Всплывающее меню" (PopupMenu): компоновка пунктов и управление окном.

use std::cell::RefCell;
use std::rc::Rc;

use crate::color::Color;
use crate::field::anchor::Anchor;
use crate::field::{apply_alpha, Field, Invalidate, TextAnchor};
use crate::geometry::Rect;
use crate::x11::window::WindowType;
use crate::x11::X11Backend;

use super::item::{MenuActionKind, PopupMenuItem, PopupStyle};

const DEFAULT_ITEM_H: i32 = 30;
const DEFAULT_SEP_H: i32 = 9;
const DEFAULT_PAD: i32 = 5;
const DEFAULT_WIDTH: i32 = 220;

pub struct PopupMenu {
    pub(super) items: Vec<PopupMenuItem>,
    pub(super) style: PopupStyle,
    pub item_h: i32,
    pub pad: i32,
    pub width: i32,
    pub height: Option<i32>,
    pub(super) popup_field: Option<Field>,
    pub(super) action_idx: Rc<RefCell<Option<usize>>>,
    pub(super) on_execute: Option<Rc<RefCell<dyn FnMut(&MenuActionKind)>>>,
    pub(super) item_rects: Vec<Option<Rect>>,
    pub(super) active_submenu: Option<(usize, Box<PopupMenu>)>,
    pub(super) x11_cache: Option<Rc<X11Backend>>,
    pub(super) screen_rect_cache: Rect,
}

impl PopupMenu {
    pub fn new(items: Vec<PopupMenuItem>) -> Self {
        Self {
            items,
            style: PopupStyle::default(),
            item_h: DEFAULT_ITEM_H,
            pad: DEFAULT_PAD,
            width: DEFAULT_WIDTH,
            height: None,
            popup_field: None,
            action_idx: Rc::new(RefCell::new(None)),
            on_execute: None,
            item_rects: Vec::new(),
            active_submenu: None,
            x11_cache: None,
            screen_rect_cache: Rect::new(0, 0, 1920, 1080),
        }
    }

    pub fn with_executor<F>(mut self, f: F) -> Self
    where
        F: FnMut(&MenuActionKind) + 'static,
    {
        self.on_execute = Some(Rc::new(RefCell::new(f)));
        self
    }

    pub fn with_style(mut self, style: PopupStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_item_size(mut self, item_h: i32, pad: i32) -> Self {
        self.item_h = item_h;
        self.pad = pad;
        self
    }

    pub fn with_width(mut self, width: i32) -> Self {
        self.width = width;
        self
    }

    pub fn with_height(mut self, height: i32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn rect(&self) -> Option<Rect> {
        self.popup_field.as_ref().map(|p| p.rect())
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        if let Some((_, sub)) = &self.active_submenu {
            if sub.contains(x, y) {
                return true;
            }
        }
        self.popup_field
            .as_ref()
            .map(|p| p.rect().contains(x, y))
            .unwrap_or(false)
    }

    pub fn open(
        &mut self,
        x11: Rc<X11Backend>,
        x: i32,
        y: i32,
        screen_rect: Rect,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.open_internal(x11, x, y, screen_rect, true)
    }

    pub(super) fn open_internal(
        &mut self,
        x11: Rc<X11Backend>,
        x: i32,
        y: i32,
        screen_rect: Rect,
        grab: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.close();
        self.x11_cache = Some(Rc::clone(&x11));
        self.screen_rect_cache = screen_rect;

        let total_items_h: i32 = self
            .items
            .iter()
            .map(|it| if it.is_separator { DEFAULT_SEP_H } else { self.item_h })
            .sum();

        let max_screen_h = (screen_rect.h - 16).max(self.item_h + self.pad * 2);
        let raw_h = self.height.unwrap_or(self.pad * 2 + total_items_h);

        let cols = if raw_h > max_screen_h && total_items_h > 0 {
            ((raw_h as f32) / (max_screen_h as f32)).ceil() as i32
        } else {
            1
        }
        .max(1);

        let items_per_col = ((self.items.len() as f32) / (cols as f32)).ceil() as usize;
        let col_w = self.width;
        let total_w = col_w * cols;
        let h = raw_h.min(max_screen_h);

        let max_x = (screen_rect.w - total_w).max(0);
        let max_y = (screen_rect.h - h).max(0);
        let cx = x.clamp(screen_rect.x, screen_rect.x + max_x);
        let cy = y.clamp(screen_rect.y, screen_rect.y + max_y);

        let mut p = Field::window_with_type(
            Rc::clone(&x11),
            WindowType::PopupMenu,
            false,
            cx,
            cy,
            total_w as u16,
            h as u16,
        )?;

        p.set_title("menu")?;
        p.set_clamp_to_screen(true);
        p.set_grab_pointer(grab);

        let style = self.style;
        let w_radius = style.window_radius;
        p.set_on_draw(move |buf, area, _theme, alpha| {
            buf.fill_rounded_rect(area, w_radius, apply_alpha(style.bg, alpha));
            buf.draw_rounded_border(
                area,
                w_radius,
                style.border_width,
                apply_alpha(style.border, alpha),
            );
        });

        self.item_rects = vec![None; self.items.len()];
        let item_w = col_w - 2 * self.pad;
        let mut cur_col = 0;
        let mut cur_y = self.pad;
        let mut count_in_col = 0usize;

        for (i, item) in self.items.iter().enumerate() {
            if cols > 1 && count_in_col >= items_per_col && cur_col + 1 < cols {
                cur_col += 1;
                cur_y = self.pad;
                count_in_col = 0;
            }
            let base_x = cur_col * col_w + self.pad;

            if item.is_separator {
                let line_y = cur_y + DEFAULT_SEP_H / 2;
                let mut sep = Field::new(base_x + 8, line_y, (item_w - 16).max(1), 1);
                sep.set_bg(Some(style.border));
                sep.set_layer(0);
                p.add_child(sep);
                cur_y += DEFAULT_SEP_H;
                count_in_col += 1;
                continue;
            }

            let mut f = Field::new(base_x, cur_y, item_w, self.item_h);
            self.item_rects[i] = Some(Rect::new(base_x, cur_y, item_w, self.item_h));

            f.set_bg(Some(Color::TRANSPARENT));
            f.set_bg_hover(Some(style.bg_hover));
            f.set_bg_pressed(Some(style.bg_pressed));
            let i_radius = style.item_radius;
            f.set_border_radius_each(i_radius.0, i_radius.1, i_radius.2, i_radius.3);
            f.set_border(Some(Color::TRANSPARENT));
            f.set_border_hover(Some(style.border_hover));
            f.set_border_width(1);

            let has_sub = item.submenu.is_some();
            let right_reserved = if has_sub {
                24
            } else if item.shortcut.is_some() {
                64
            } else {
                0
            };
            let label_w = (item_w - right_reserved).max(40);
            let mut lbl_field = Field::new(0, 0, label_w, self.item_h);
            lbl_field.set_bg(Some(Color::TRANSPARENT));
            lbl_field.set_text(&item.label);
            lbl_field.set_text_anchor(TextAnchor::TopLeft { padding: 8 });
            lbl_field.set_text_size(12.5);
            lbl_field.set_text_color(style.text_color);
            lbl_field.set_text_one_line(false);
            f.add_child(lbl_field);

            if let Some((iw, ih, ref pixels)) = item.icon {
                f.set_image(iw, ih, pixels.clone());
            }

            if has_sub {
                let mut arrow_field = Field::new(0, 0, 20, self.item_h);
                arrow_field.set_bg(Some(Color::TRANSPARENT));
                arrow_field.set_text(">");
                arrow_field.set_text_anchor(TextAnchor::Center { padding: 2 });
                arrow_field.set_text_size(12.0);
                arrow_field.set_text_color(apply_alpha(style.text_color, 0.7));
                arrow_field.set_anchor(Anchor::CENTER_RIGHT);
                arrow_field.set_offset_px(-4, 0);
                f.add_child(arrow_field);
            } else if let Some(sc) = &item.shortcut {
                let sc_w = 60;
                let mut sc_field = Field::new(0, 0, sc_w, self.item_h);
                sc_field.set_bg(Some(Color::TRANSPARENT));
                sc_field.set_text(sc);
                sc_field.set_text_anchor(TextAnchor::TopLeft { padding: 8 });
                sc_field.set_text_size(11.5);
                sc_field.set_text_color(apply_alpha(style.text_color, 0.55));
                sc_field.set_anchor(Anchor::CENTER_RIGHT);
                sc_field.set_offset_px(-4, 0);
                f.add_child(sc_field);
            }

            let act = Rc::clone(&self.action_idx);
            let idx = i;
            f.set_on_click(move |_f, _x, _y, _b| {
                *act.borrow_mut() = Some(idx);
            });

            p.add_child(f);
            cur_y += self.item_h;
            count_in_col += 1;
        }

        p.apply_geometry()?;
        p.show()?;

        if grab {
            if let Some(id) = p.window_id() {
                let _ = x11.grab_pointer(id);
            }
        }

        p.invalidate(Invalidate::Recursive);
        p.layout(Rect::new(0, 0, p.w, p.h));

        self.popup_field = Some(p);
        Ok(())
    }

    pub fn close(&mut self) {
        self.close_submenu();
        if let Some(p) = self.popup_field.take() {
            if let Some(x11) = p.x11() {
                let _ = x11.ungrab_pointer();
            }
            if p.visible {
                let _ = p.hide();
            }
        }
    }

    pub fn is_open(&self) -> bool {
        self.popup_field.is_some()
    }
}
