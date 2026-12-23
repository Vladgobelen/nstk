//! Подключение к X11.
//!
//! Одна ответственность: `x11rb::connect` и возврат `(RustConnection, screen_num)`.
//! Никаких атомов, окон, put_image — только установка соединения.

use x11rb::rust_connection::RustConnection;

/// Подключиться к X-серверу (по `$DISPLAY`).
///
/// Возвращает соединение и номер экрана по умолчанию.
pub fn connect() -> Result<(RustConnection, usize), Box<dyn std::error::Error>> {
    let (conn, screen_num) = x11rb::connect(None)?;
    Ok((conn, screen_num))
}