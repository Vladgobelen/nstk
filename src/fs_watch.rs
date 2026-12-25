//! Наблюдатель за каталогом через Linux `inotify` для `poll`-циклов без таймеров и сна.

use std::os::fd::{AsFd, BorrowedFd};
use std::path::Path;

use nix::sys::inotify::{AddWatchFlags, InitFlags, Inotify};

pub struct DirWatcher {
    inotify: Inotify,
}

impl DirWatcher {
    pub fn new(dir: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let _ = std::fs::create_dir_all(dir);
        let inotify = Inotify::init(InitFlags::IN_NONBLOCK | InitFlags::IN_CLOEXEC)?;
        let flags = AddWatchFlags::IN_CREATE
            | AddWatchFlags::IN_MOVED_TO
            | AddWatchFlags::IN_CLOSE_WRITE
            | AddWatchFlags::IN_DELETE
            | AddWatchFlags::IN_ATTRIB;
        inotify.add_watch(dir, flags)?;
        Ok(Self { inotify })
    }

    pub fn as_fd(&self) -> BorrowedFd<'_> {
        self.inotify.as_fd()
    }

    /// Вычитать накопившиеся события из очереди ядра. Возвращает `true`, если события были.
    pub fn drain(&self) -> bool {
        match self.inotify.read_events() {
            Ok(evs) => !evs.is_empty(),
            Err(_) => false,
        }
    }
}
