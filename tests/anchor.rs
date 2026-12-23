//! Интеграционные тесты привязки (anchor/scale/offset/layout).
//!
//! Без X11: используем только `Field::new` (абсолютный режим) + сеттеры
//! привязки. `layout(parent_rect)` — чистая функция над моделью.
//!
//! После декомпозиции `Field`:
//! - `f.x`, `f.y`, `f.w`, `f.h` — остаются в `Field` (горячие).
//! - `set_anchor` / `set_scale` / `set_offset_*` — работают через
//!   `Option<Box<AnchorState>>`, API не меняется.
//! - `f.is_dirty()` — остаётся.
//!
//! Запуск: `cargo test --test anchor`

use nstk::field::anchor::{Anchor, OffsetX, Scale};
use nstk::geometry::Rect;
use nstk::Field;

fn field(x: i32, y: i32, w: i32, h: i32) -> Field {
    Field::new(x, y, w, h)
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect::new(x, y, w, h)
}

// ---------------------------------------------------------------------
// Абсолютный режим (обратная совместимость)
// ---------------------------------------------------------------------

#[test]
fn no_anchor_keeps_absolute_position_and_size() {
    let mut f = field(10, 20, 30, 40);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y, f.w, f.h), (10, 20, 30, 40));
}

#[test]
fn no_anchor_ignores_parent_resize() {
    let mut f = field(10, 20, 30, 40);
    f.layout(rect(0, 0, 100, 100));
    f.layout(rect(0, 0, 500, 500));
    assert_eq!((f.x, f.y, f.w, f.h), (10, 20, 30, 40));
}

// ---------------------------------------------------------------------
// 9 якорей: углы, стороны, центр
// ---------------------------------------------------------------------

#[test]
fn anchor_top_left() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::TOP_LEFT);
    f.layout(rect(5, 7, 100, 100));
    assert_eq!((f.x, f.y), (5, 7));
}

#[test]
fn anchor_top_center() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::TOP_CENTER);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (40, 0));
}

#[test]
fn anchor_top_right() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::TOP_RIGHT);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (80, 0));
}

#[test]
fn anchor_center_left() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::CENTER_LEFT);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (0, 40));
}

#[test]
fn anchor_center() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::CENTER);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (40, 40));
}

#[test]
fn anchor_center_right() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::CENTER_RIGHT);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (80, 40));
}

#[test]
fn anchor_bottom_left() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::BOTTOM_LEFT);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (0, 80));
}

#[test]
fn anchor_bottom_center() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::BOTTOM_CENTER);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (40, 80));
}

#[test]
fn anchor_bottom_right() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::BOTTOM_RIGHT);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (80, 80));
}

// ---------------------------------------------------------------------
// Якорь + смещение (px)
// ---------------------------------------------------------------------

#[test]
fn anchor_top_left_with_px_offset() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_offset_px(5, 7);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (5, 7));
}

#[test]
fn anchor_bottom_right_with_px_offset() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::BOTTOM_RIGHT);
    f.set_offset_px(-10, -10);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (70, 70));
}

#[test]
fn anchor_center_with_px_offset() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::CENTER);
    f.set_offset_px(0, -10);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (40, 30));
}

// ---------------------------------------------------------------------
// Якорь + смещение (доля)
// ---------------------------------------------------------------------

#[test]
fn anchor_top_left_with_frac_offset() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_offset_frac(0.1, 0.2);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (10, 20));
}

#[test]
fn frac_offset_scales_with_parent() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_offset_frac(0.1, 0.1);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.y), (10, 10));
    f.layout(rect(0, 0, 200, 200));
    assert_eq!((f.x, f.y), (20, 20));
}

// ---------------------------------------------------------------------
// Scale: растяжение размера вместе с родителем
// ---------------------------------------------------------------------

#[test]
fn scale_h_stretches_width() {
    let mut f = field(0, 0, 50, 10);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale_h(true);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!(f.w, 50);
    f.layout(rect(0, 0, 200, 100));
    assert_eq!(f.w, 100);
    assert_eq!(f.h, 10);
}

#[test]
fn scale_v_stretches_height() {
    let mut f = field(0, 0, 10, 50);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale_v(true);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!(f.h, 50);
    f.layout(rect(0, 0, 100, 200));
    assert_eq!(f.h, 100);
    assert_eq!(f.w, 10);
}

#[test]
fn scale_both_stretches_axes_independently() {
    let mut f = field(0, 0, 50, 50);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale(Scale::BOTH);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.w, f.h), (50, 50));
    f.layout(rect(0, 0, 200, 200));
    assert_eq!((f.w, f.h), (100, 100));
}

#[test]
fn scale_none_keeps_size() {
    let mut f = field(0, 0, 50, 50);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale(Scale::NONE);
    f.layout(rect(0, 0, 100, 100));
    f.layout(rect(0, 0, 500, 500));
    assert_eq!((f.w, f.h), (50, 50));
}

#[test]
fn scale_with_right_anchor_keeps_right_edge() {
    let mut f = field(0, 0, 50, 10);
    f.set_anchor(Anchor::TOP_RIGHT);
    f.set_scale_h(true);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.w), (50, 50));
    f.layout(rect(0, 0, 200, 100));
    assert_eq!((f.x, f.w), (100, 100));
}

#[test]
fn scale_with_center_anchor_keeps_center() {
    let mut f = field(0, 0, 50, 10);
    f.set_anchor(Anchor::TOP_CENTER);
    f.set_scale_h(true);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!((f.x, f.w), (25, 50));
    f.layout(rect(0, 0, 200, 100));
    assert_eq!((f.x, f.w), (50, 100));
}

// ---------------------------------------------------------------------
// Scale::ASPECT — сохранение пропорций
// ---------------------------------------------------------------------

#[test]
fn scale_aspect_keeps_ratio_when_parent_grows_horizontally() {
    let mut f = field(0, 0, 200, 100);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale(Scale::ASPECT);
    f.layout(rect(0, 0, 800, 600));
    assert_eq!((f.w, f.h), (200, 100));
    f.layout(rect(0, 0, 1600, 600));
    assert_eq!((f.w, f.h), (200, 100));
}

#[test]
fn scale_aspect_grows_both_when_parent_grows_both() {
    let mut f = field(0, 0, 200, 100);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale(Scale::ASPECT);
    f.layout(rect(0, 0, 800, 600));
    assert_eq!((f.w, f.h), (200, 100));
    f.layout(rect(0, 0, 1600, 1200));
    assert_eq!((f.w, f.h), (400, 200));
}

#[test]
fn scale_aspect_uses_min_factor_on_uneven_growth() {
    let mut f = field(0, 0, 200, 100);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale(Scale::ASPECT);
    f.layout(rect(0, 0, 800, 600));
    f.layout(rect(0, 0, 2400, 900));
    assert_eq!((f.w, f.h), (300, 150));
}

#[test]
fn scale_aspect_shrinks_proportionally() {
    let mut f = field(0, 0, 200, 100);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale(Scale::ASPECT);
    f.layout(rect(0, 0, 800, 600));
    f.layout(rect(0, 0, 400, 300));
    assert_eq!((f.w, f.h), (100, 50));
}

#[test]
fn scale_aspect_with_center_anchor_keeps_center() {
    let mut f = field(0, 0, 200, 100);
    f.set_anchor(Anchor::CENTER);
    f.set_scale(Scale::ASPECT);
    f.layout(rect(0, 0, 800, 600));
    assert_eq!((f.x, f.y, f.w, f.h), (300, 250, 200, 100));
    f.layout(rect(0, 0, 1600, 600));
    assert_eq!((f.x, f.y, f.w, f.h), (700, 250, 200, 100));
}

#[test]
fn scale_aspect_with_bottom_right_anchor_keeps_corner() {
    let mut f = field(0, 0, 200, 100);
    f.set_anchor(Anchor::BOTTOM_RIGHT);
    f.set_scale(Scale::ASPECT);
    f.layout(rect(0, 0, 800, 600));
    assert_eq!((f.x, f.y, f.w, f.h), (600, 500, 200, 100));
    f.layout(rect(0, 0, 1600, 1200));
    assert_eq!((f.x, f.y, f.w, f.h), (1200, 1000, 400, 200));
}

// ---------------------------------------------------------------------
// Рекурсия в детей
// ---------------------------------------------------------------------

#[test]
fn child_with_anchor_moves_on_parent_resize() {
    let mut parent = field(0, 0, 100, 100);
    parent.set_anchor(Anchor::TOP_LEFT);
    parent.set_scale(Scale::BOTH);
    let mut child = field(0, 0, 20, 20);
    child.set_anchor(Anchor::BOTTOM_RIGHT);
    parent.add_child(child);

    parent.layout(rect(0, 0, 100, 100));
    let c = parent.child(0).unwrap();
    assert_eq!((c.x, c.y), (80, 80));

    parent.layout(rect(0, 0, 200, 200));
    let c = parent.child(0).unwrap();
    assert_eq!((c.x, c.y), (180, 180));
}

#[test]
fn absolute_child_does_not_move_on_parent_resize() {
    let mut parent = field(0, 0, 100, 100);
    parent.set_anchor(Anchor::TOP_LEFT);
    let child = field(10, 10, 20, 20);
    parent.add_child(child);

    parent.layout(rect(0, 0, 100, 100));
    let c = parent.child(0).unwrap();
    assert_eq!((c.x, c.y), (10, 10));

    parent.layout(rect(0, 0, 500, 500));
    let c = parent.child(0).unwrap();
    assert_eq!((c.x, c.y), (10, 10));
}

// ---------------------------------------------------------------------
// Идемпотентность
// ---------------------------------------------------------------------

#[test]
fn layout_is_idempotent() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::CENTER);
    f.layout(rect(0, 0, 100, 100));
    let before = (f.x, f.y, f.w, f.h, f.is_dirty());
    f.layout(rect(0, 0, 100, 100));
    let after = (f.x, f.y, f.w, f.h, f.is_dirty());
    assert_eq!(before, after);
}

// ---------------------------------------------------------------------
// clear_anchor
// ---------------------------------------------------------------------

#[test]
fn clear_anchor_preserves_current_geometry() {
    let mut f = field(0, 0, 20, 20);
    f.set_anchor(Anchor::CENTER);
    f.layout(rect(0, 0, 100, 100));
    let (x, y, w, h) = (f.x, f.y, f.w, f.h);
    f.clear_anchor();
    assert_eq!((f.x, f.y, f.w, f.h), (x, y, w, h));
    f.layout(rect(0, 0, 500, 500));
    assert_eq!((f.x, f.y, f.w, f.h), (x, y, w, h));
}

// ---------------------------------------------------------------------
// set_base_parent / set_base_size
// ---------------------------------------------------------------------

#[test]
fn set_base_parent_fixes_scale_origin() {
    let mut f = field(0, 0, 50, 10);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale_h(true);
    f.set_base_parent(200, 100);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!(f.w, 25);
    f.layout(rect(0, 0, 200, 100));
    assert_eq!(f.w, 50);
}

#[test]
fn set_base_size_changes_scaled_size() {
    let mut f = field(0, 0, 50, 10);
    f.set_anchor(Anchor::TOP_LEFT);
    f.set_scale_h(true);
    f.set_base_size(100, 10);
    f.layout(rect(0, 0, 100, 100));
    assert_eq!(f.w, 100);
    f.layout(rect(0, 0, 200, 100));
    assert_eq!(f.w, 200);
}

// ---------------------------------------------------------------------
// Комбинированные сценарии (то, что реально нужно в UI)
// ---------------------------------------------------------------------

#[test]
fn statusbar_stretches_horizontally_keeps_height() {
    let mut bar = field(0, 0, 800, 24);
    bar.set_anchor(Anchor::BOTTOM_LEFT);
    bar.set_scale_h(true);
    bar.layout(rect(0, 0, 800, 600));
    assert_eq!((bar.x, bar.y, bar.w, bar.h), (0, 576, 800, 24));
    bar.layout(rect(0, 0, 1200, 600));
    assert_eq!((bar.x, bar.y, bar.w, bar.h), (0, 576, 1200, 24));
}

#[test]
fn button_top_center_fixed_size() {
    let mut btn = field(0, 0, 120, 32);
    btn.set_anchor(Anchor::TOP_CENTER);
    btn.set_offset_px(0, 10);
    btn.layout(rect(0, 0, 800, 600));
    assert_eq!((btn.x, btn.y, btn.w, btn.h), (340, 10, 120, 32));
    btn.layout(rect(0, 0, 1200, 600));
    assert_eq!((btn.x, btn.y, btn.w, btn.h), (540, 10, 120, 32));
}

#[test]
fn input_field_stretches_horizontally_with_margins() {
    let mut input = field(0, 0, 780, 30);
    input.set_anchor(Anchor::TOP_LEFT);
    input.set_scale_h(true);
    input.set_offset_x(OffsetX::Px(10));
    input.layout(rect(0, 0, 800, 600));
    assert_eq!((input.x, input.w), (10, 780));
    input.layout(rect(0, 0, 1200, 600));
    assert_eq!((input.x, input.w), (10, 1170));
}

#[test]
fn full_panel_layout() {
    let mut panel = field(0, 0, 800, 600);
    panel.set_anchor(Anchor::TOP_LEFT);
    panel.set_scale(Scale::BOTH);

    let mut header = field(0, 0, 800, 40);
    header.set_anchor(Anchor::TOP_LEFT);
    header.set_scale_h(true);

    let mut sidebar = field(0, 0, 200, 560);
    sidebar.set_anchor(Anchor::TOP_LEFT);
    sidebar.set_scale_v(true);
    sidebar.set_offset_px(0, 40);

    let mut statusbar = field(0, 0, 800, 24);
    statusbar.set_anchor(Anchor::BOTTOM_LEFT);
    statusbar.set_scale_h(true);

    panel.add_child(header);
    panel.add_child(sidebar);
    panel.add_child(statusbar);
    panel.layout(rect(0, 0, 800, 600));

    let h = panel.child(0).unwrap();
    assert_eq!((h.x, h.y, h.w, h.h), (0, 0, 800, 40));
    let s = panel.child(1).unwrap();
    assert_eq!((s.x, s.y, s.w, s.h), (0, 40, 200, 560));
    let b = panel.child(2).unwrap();
    assert_eq!((b.x, b.y, b.w, b.h), (0, 576, 800, 24));

    panel.layout(rect(0, 0, 1200, 800));
    let h = panel.child(0).unwrap();
    assert_eq!(h.w, 1200);
    let s = panel.child(1).unwrap();
    assert_eq!(s.h, 747);
    let b = panel.child(2).unwrap();
    assert_eq!((b.y, b.w), (776, 1200));
}