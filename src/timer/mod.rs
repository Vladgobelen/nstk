//! Таймер — самостоятельный инструмент тулкита.
//!
//! Не привязан к `Field`. Панель/приложение держит `Vec<Timer>`,
//! в poll ставит дедлайн по `next_tick`, после poll зовёт `tick`.
//! Если `tick` вернул `true` — пора перерисовать.

use std::time::{Duration, Instant};

pub struct Timer {
    interval: Duration,
    next: Instant,
    f: Box<dyn FnMut() -> bool>,
    active: bool,
}

impl Timer {
    pub fn new<F>(interval: Duration, f: F) -> Self
    where
        F: FnMut() -> bool + 'static,
    {
        Self {
            interval,
            next: Instant::now() + interval,
            f: Box::new(f),
            active: true,
        }
    }

    /// Когда следующий тик (для poll-дедлайна).
    pub fn next_tick(&self) -> Option<Instant> {
        if self.active { Some(self.next) } else { None }
    }

    /// Если пора — зовёт `f`, переносит `next`. Возвращает `true`,
    /// если тик был и `f` вернул `true` (нужна перерисовка).
    pub fn tick(&mut self, now: Instant) -> bool {
        if !self.active {
            return false;
        }
        if now < self.next {
            return false;
        }
        self.next = now + self.interval;
        (self.f)()
    }

    pub fn pause(&mut self) { self.active = false; }

    pub fn resume(&mut self) {
        self.active = true;
        self.next = Instant::now() + self.interval;
    }

    pub fn is_active(&self) -> bool { self.active }
}