//! `present` — сделать `put_image` своего буфера в X11-окно (с поддержкой выреза `clip_hole`).

use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};

use super::super::Field;

impl Field {
    pub fn present(&self) {
        let (Some(ws), Some(x11)) = (self.window.as_ref(), self.x11.as_ref()) else {
            return;
        };
        let conn = x11.conn.borrow();
        let w = ws.buf.width as i32;
        let h = ws.buf.height as i32;
        if w <= 0 || h <= 0 {
            return;
        }

        if let Some(hole) = self.clip_hole {
            let hx0 = hole.x.clamp(0, w);
            let hy0 = hole.y.clamp(0, h);
            let hx1 = hole.right().clamp(0, w);
            let hy1 = hole.bottom().clamp(0, h);

            let send_band = |rx: i32, ry: i32, rw: i32, rh: i32| {
                if rw <= 0 || rh <= 0 {
                    return;
                }
                let mut strip = vec![0u32; (rw * rh) as usize];
                for row in 0..rh {
                    let src_off = ((ry + row) * w + rx) as usize;
                    let dst_off = (row * rw) as usize;
                    strip[dst_off..dst_off + rw as usize]
                        .copy_from_slice(&ws.buf.data[src_off..src_off + rw as usize]);
                }
                let bytes: &[u8] = unsafe {
                    std::slice::from_raw_parts(strip.as_ptr() as *const u8, strip.len() * 4)
                };
                let _ = conn.put_image(
                    ImageFormat::Z_PIXMAP,
                    ws.win.inner.id,
                    ws.win.inner.gc,
                    rw as u16,
                    rh as u16,
                    rx as i16,
                    ry as i16,
                    0,
                    ws.win.inner.depth,
                    bytes,
                );
            };

            // Верхняя, нижняя, левая и правая полосы вокруг клиентского окна
            send_band(0, 0, w, hy0);
            send_band(0, hy1, w, h - hy1);
            send_band(0, hy0, hx0, hy1 - hy0);
            send_band(hx1, hy0, w - hx1, hy1 - hy0);
            let _ = x11rb::connection::Connection::flush(&*conn);
            return;
        }

        let _ = crate::x11::window::put_image(
            &conn,
            &ws.win.inner,
            ws.buf.width,
            ws.buf.height,
            &ws.buf.data,
        );
    }
}
