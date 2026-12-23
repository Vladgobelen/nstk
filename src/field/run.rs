//! Базовый цикл событий `Field::run` и `Field::handle_event`.

use std::os::fd::BorrowedFd;
use std::rc::Rc;

use crate::field::{Field, Invalidate, Theme};
use crate::geometry::Rect;
use crate::x11::X11Backend;

impl Field {
    /// Обработать одно X11-событие для этого окна. Возвращает `true`, если событие обработано.
    pub fn handle_event(
        &mut self,
        ev: &x11rb::protocol::Event,
        theme: &Theme,
    ) -> bool {
        let cur_win_id = self.window_id();

        match ev {
            x11rb::protocol::Event::Expose(e) => {
                if Some(e.window) == cur_win_id {
                    self.invalidate(Invalidate::Recursive);
                    true
                } else {
                    false
                }
            }
            x11rb::protocol::Event::ConfigureNotify(e) => {
                if Some(e.window) == cur_win_id {
                    self.sync_geometry(
                        e.x as i32,
                        e.y as i32,
                        e.width as i32,
                        e.height as i32,
                    );
                    true
                } else {
                    false
                }
            }
            x11rb::protocol::Event::LeaveNotify(e) => {
                if Some(e.event) == cur_win_id {
                    if self.handle_hover(-1, -1) {
                        self.invalidate(Invalidate::SelfOnly);
                    }
                    true
                } else {
                    false
                }
            }
            x11rb::protocol::Event::ButtonPress(e) => {
                if Some(e.event) != cur_win_id {
                    return false;
                }
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                self.last_cursor = (ax, ay);
                let (lx, ly) = (ax - self.x, ay - self.y);

                let is_drag = self.handle_press(lx, ly, e.detail);
                if !is_drag && self.handle_click(lx, ly, e.detail) {
                    self.invalidate(Invalidate::SelfOnly);
                }
                true
            }
            x11rb::protocol::Event::MotionNotify(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                let dx = ax - self.last_cursor.0;
                let dy = ay - self.last_cursor.1;
                self.last_cursor = (ax, ay);

                if self.handle_motion(dx, dy, ax, ay) {
                    self.invalidate(Invalidate::SelfOnly);
                    true
                } else if Some(e.event) == cur_win_id {
                    let (lx, ly) = (ax - self.x, ay - self.y);
                    if self.handle_hover(lx, ly) {
                        self.invalidate(Invalidate::SelfOnly);
                    }
                    true
                } else {
                    false
                }
            }
            x11rb::protocol::Event::ButtonRelease(e) => {
                let (ax, ay) = (e.root_x as i32, e.root_y as i32);
                self.handle_release(e.detail, ax, ay, Some(theme));
                Some(e.event) == cur_win_id
            }
            x11rb::protocol::Event::KeyPress(e) => {
                if Some(e.event) != cur_win_id {
                    return false;
                }
                let ch = match e.detail {
                    65 => ' ',
                    36 => '\n',
                    9 => '\t',
                    _ => '\0',
                };
                if ch != '\0' && self.handle_key(ch, e.state.into()) {
                    self.invalidate(Invalidate::SelfOnly);
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    /// Стандартный цикл событий окна: poll + poll_event + handle_event + render.
    pub fn run(
        &mut self,
        x11: Rc<X11Backend>,
        theme: &Theme,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let fd = x11.as_raw_fd();

        self.layout(Rect::new(0, 0, self.w, self.h));
        self.render(theme);
        self.clear_dirty();

        loop {
            let mut fds = [nix::poll::PollFd::new(
                unsafe { BorrowedFd::borrow_raw(fd) },
                nix::poll::PollFlags::POLLIN,
            )];

            match nix::poll::poll(&mut fds, nix::poll::PollTimeout::NONE) {
                Ok(_) => {}
                Err(nix::errno::Errno::EINTR) => continue,
                Err(e) => return Err(format!("poll failed: {e}").into()),
            }

            while let Some(ev) = x11.poll_event()? {
                self.handle_event(&ev, theme);
            }

            if self.is_dirty() {
                self.layout(Rect::new(0, 0, self.w, self.h));
                self.render(theme);
                self.clear_dirty();
            }
        }
    }
}
