//! Виджет "Всплывающее меню" (PopupMenu) с поддержкой вложенных подменю.

use std::cell::RefCell;
use std::rc::Rc;

use crate::color::Color;
use crate::field::anchor::Anchor;
use crate::field::{apply_alpha, Field, Invalidate, TextAnchor, Theme};
use crate::geometry::Rect;
use crate::x11::window::WindowType;
use crate::x11::X11Backend;

const DEFAULT_ITEM_H: i32 = 30;
const DEFAULT_SEP_H: i32 = 9;
const DEFAULT_PAD: i32 = 5;
const DEFAULT_WIDTH: i32 = 220;

#[derive(Clone)]
pub enum MenuActionKind {
    None,
    Run(String),
    CloseGroup(Vec<u32>),
    TogglePanelLock,
    ToggleWidgetsLock,
}

#[derive(Clone)]
pub struct PopupMenuItem {
    pub label: String,
    pub action: MenuActionKind,
    pub icon: Option<(i32, i32, Vec<u32>)>,
    pub shortcut: Option<String>,
    pub submenu: Option<Vec<PopupMenuItem>>,
    pub is_separator: bool,
}

impl PopupMenuItem {
    pub fn new(label: impl Into<String>, action: MenuActionKind) -> Self {
        Self {
            label: label.into(),
            action,
            icon: None,
            shortcut: None,
            submenu: None,
            is_separator: false,
        }
    }

    pub fn with_icon(mut self, w: i32, h: i32, pixels: Vec<u32>) -> Self {
        self.icon = Some((w, h, pixels));
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn with_submenu(mut self, items: Vec<PopupMenuItem>) -> Self {
        self.submenu = Some(items);
        self
    }

    pub fn separator() -> Self {
        Self {
            label: String::new(),
            action: MenuActionKind::None,
            icon: None,
            shortcut: None,
            submenu: None,
            is_separator: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct PopupStyle {
    pub bg: Color,
    pub bg_hover: Color,
    pub bg_pressed: Color,
    pub border: Color,
    pub border_hover: Color,
    pub border_width: i32,
    pub window_radius: (i32, i32, i32, i32),
    pub item_radius: (i32, i32, i32, i32),
    pub text_color: Color,
    pub text_anchor: TextAnchor,
}

impl Default for PopupStyle {
    fn default() -> Self {
        Self {
            bg: Color::rgb(0x28, 0x2A, 0x34),
            bg_hover: Color::rgb(0x3E, 0x4A, 0x68),
            bg_pressed: Color::rgb(0x32, 0x3C, 0x56),
            border: Color::rgb(0x4A, 0x4E, 0x5E),
            border_hover: Color::rgb(0x68, 0x88, 0xC0),
            border_width: 1,
            window_radius: (6, 6, 6, 6),
            item_radius: (4, 4, 4, 4),
            text_color: Color::rgb(0xF0, 0xF0, 0xF5),
            text_anchor: TextAnchor::TopLeft { padding: 10 },
        }
    }
}

pub struct PopupMenu {
    items: Vec<PopupMenuItem>,
    style: PopupStyle,
    pub item_h: i32,
    pub pad: i32,
    pub width: i32,
    pub height: Option<i32>,
    popup_field: Option<Field>,
    action_idx: Rc<RefCell<Option<usize>>>,
    on_execute: Option<Rc<RefCell<dyn FnMut(&MenuActionKind)>>>,
    item_rects: Vec<Option<Rect>>,
    active_submenu: Option<(usize, Box<PopupMenu>)>,
    x11_cache: Option<Rc<X11Backend>>,
    screen_rect_cache: Rect,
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

    fn open_internal(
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

    fn close_submenu(&mut self) {
        if let Some((_, mut sub)) = self.active_submenu.take() {
            sub.close_without_ungrab();
        }
    }

    fn close_without_ungrab(&mut self) {
        self.close_submenu();
        if let Some(mut p) = self.popup_field.take() {
            p.grab_pointer = false;
            if p.visible {
                let _ = p.hide();
            }
        }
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

    fn open_submenu_for(&mut self, idx: usize, parent_rect: Rect, theme: &Theme) {
        if let Some((cur_idx, _)) = &self.active_submenu {
            if *cur_idx == idx {
                return;
            }
        }
        self.close_submenu();

        let Some(item) = self.items.get(idx) else {
            return;
        };
        let Some(sub_items) = item.submenu.clone() else {
            return;
        };
        let Some(item_rect) = self.item_rects.get(idx).and_then(|r| *r) else {
            return;
        };
        let Some(x11) = self.x11_cache.as_ref().map(Rc::clone) else {
            return;
        };

        let mut sub_menu = PopupMenu::new(sub_items)
            .with_style(self.style)
            .with_item_size(self.item_h, self.pad)
            .with_width(self.width);

        if let Some(exec) = &self.on_execute {
            sub_menu.on_execute = Some(Rc::clone(exec));
        }

        // Небольшое перекрытие (4px) с родительским окном, чтобы при переходе мыши не было зазора
        let sub_x_right = parent_rect.x + parent_rect.w - 4;
        let sub_x_left = parent_rect.x - self.width + 4;
        let sub_x = if sub_x_right + self.width <= self.screen_rect_cache.right() {
            sub_x_right
        } else {
            sub_x_left.max(self.screen_rect_cache.x)
        };
        let sub_y = parent_rect.y + item_rect.y;

        if sub_menu
            .open_internal(x11, sub_x, sub_y, self.screen_rect_cache, false)
            .is_ok()
        {
            if let Some(sp) = sub_menu.popup_field.as_mut() {
                sp.render(theme);
                sp.clear_dirty();
            }
            self.active_submenu = Some((idx, Box::new(sub_menu)));
        }
    }

    pub fn handle_event(&mut self, ev: &x11rb::protocol::Event, theme: &Theme) -> bool {
        // 1. Если мышь или клик в активном подменю — отдаём событие ему
        let mut sub_closed_by_action = false;
        if let Some((_, sub)) = self.active_submenu.as_mut() {
            let hit_sub = match ev {
                x11rb::protocol::Event::ButtonPress(e) => {
                    sub.contains(e.root_x as i32, e.root_y as i32)
                }
                x11rb::protocol::Event::MotionNotify(e) => {
                    sub.contains(e.root_x as i32, e.root_y as i32)
                }
                x11rb::protocol::Event::ButtonRelease(e) => {
                    sub.contains(e.root_x as i32, e.root_y as i32)
                }
                x11rb::protocol::Event::Expose(_) => true,
                _ => false,
            };

            if hit_sub {
                sub.handle_event(ev, theme);
                if !sub.is_open() {
                    sub_closed_by_action = true;
                } else {
                    return true;
                }
            }
        }

        if sub_closed_by_action {
            self.close();
            return true;
        }

        // 2. Обрабатываем событие в родительском меню
        let Some(mut p) = self.popup_field.take() else {
            return false;
        };
        let parent_rect = p.rect();

        let mut handled = false;
        let mut hovered_item: Option<usize> = None;

        match ev {
            x11rb::protocol::Event::ButtonPress(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                let (lx, ly) = (ax - p.x, ay - p.y);
                let _ = p.handle_press(lx, ly, e.detail);
                let _ = p.handle_click(lx, ly, e.detail);
                p.invalidate(Invalidate::SelfOnly);
                handled = true;
            }
            x11rb::protocol::Event::MotionNotify(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                let (lx, ly) = (ax - p.x, ay - p.y);
                let _ = p.handle_motion(0, 0, ax, ay);
                if p.handle_hover(lx, ly) {
                    p.invalidate(Invalidate::SelfOnly);
                }
                for (i, r_opt) in self.item_rects.iter().enumerate() {
                    if let Some(r) = r_opt {
                        // Проверяем попадание по Y строки (включая отступы по бокам),
                        // чтобы подменю не мигало при движении курсора к краю окна
                        if ly >= r.y && ly < r.y + r.h && lx >= 0 && lx < parent_rect.w {
                            hovered_item = Some(i);
                            break;
                        }
                    }
                }
                handled = true;
            }
            x11rb::protocol::Event::ButtonRelease(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                p.handle_release(e.detail, ax, ay, Some(theme));
                handled = true;
            }
            x11rb::protocol::Event::Expose(e) => {
                if Some(e.window) == p.window_id() {
                    p.invalidate(Invalidate::Recursive);
                }
                handled = true;
            }
            _ => {}
        }

        if p.visible {
            if p.is_dirty() {
                p.render(theme);
                p.clear_dirty();
            }
            self.popup_field = Some(p);
        } else {
            self.close_submenu();
        }

        // Открываем подменю при наведении на раздел или закрываем, только если курсор перешёл на другой пункт
        if let Some(h_idx) = hovered_item {
            if self.items.get(h_idx).and_then(|it| it.submenu.as_ref()).is_some() {
                self.open_submenu_for(h_idx, parent_rect, theme);
            } else {
                self.close_submenu();
            }
        }

        let selected = self.action_idx.borrow_mut().take();
        if let Some(idx) = selected {
            let has_sub = self.items.get(idx).and_then(|it| it.submenu.as_ref()).is_some();
            if has_sub {
                self.open_submenu_for(idx, parent_rect, theme);
            } else {
                let action = self.items.get(idx).map(|it| it.action.clone());
                self.close();
                if let (Some(act), Some(exec)) = (action, self.on_execute.as_ref()) {
                    (exec.borrow_mut())(&act);
                }
            }
        }

        handled
    }

    pub fn is_open(&self) -> bool {
        self.popup_field.is_some()
    }
}
