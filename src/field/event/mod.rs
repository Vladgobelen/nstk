//! События поля: разделены по ответственности (клик, hover, клавиатура, drag).

pub mod click;
pub mod drag;
pub mod hover;
pub mod key;

use super::Field;

pub(super) fn local_hit(f: &Field, x: i32, y: i32) -> bool {
    x >= 0 && x < f.w && y >= 0 && y < f.h
}
