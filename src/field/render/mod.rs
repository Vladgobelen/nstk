//! Отрисовка поля.
//!
//! - `compose` — нарисовать себя и детей в СВОЙ буфер (Root/Popup), без `put_image`;
//! - `present` — сделать `put_image` своего буфера в X11-окно;
//! - `draw_into` — нарисовать себя и детей в ЧУЖОЙ буфер по координатам (Child);
//! - `render` — compose + present для Root/Popup (одна операция «нарисуй окно»);
//! - `paint` — общая утилита «нарисуй тело поля» (приватная).

mod compose;
mod draw_into;
mod paint;
mod present;

use super::{Field, FieldKind, Theme};

impl Field {
    /// Отрисовать поле и всех детей в его собственный буфер, затем
    /// вывести буфер в X11-окно. Только для Root/Popup.
    ///
    /// Панель зовёт это одной строкой. Вся композиция дерева — здесь.
    pub fn render(&mut self, theme: &Theme) {
        match self.kind {
            FieldKind::Root | FieldKind::Popup => {
                self.compose(theme);
                self.present();
            }
            FieldKind::Child => {
                // У Child нет своего окна/буфера — рендер идёт через
                // родителя (`draw_into`).
            }
        }
    }
}