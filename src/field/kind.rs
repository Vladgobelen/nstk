//! Вид поля.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Root,
    Popup,
    Child,
}

impl FieldKind {
    pub fn has_window(&self) -> bool {
        matches!(self, FieldKind::Root | FieldKind::Popup)
    }
}