use std::time::{Duration, Instant};

pub trait Timer {
    fn start(&mut self);
    fn elapsed(&self) -> Duration;
}

pub struct DefaultTimer {
    instant: Instant,
}

impl DefaultTimer {
    pub fn new() -> Self {
        Self {
            instant: Instant::now(),
        }
    }
}

impl Timer for DefaultTimer {
    fn start(&mut self) {
        self.instant = Instant::now();
    }

    fn elapsed(&self) -> Duration {
        self.instant.elapsed()
    }
}

pub struct FakeTimer {
    duration: Duration,
}

impl FakeTimer {
    pub fn new(duration: Duration) -> Self {
        Self {
            duration,
        }
    }
}

impl Timer for FakeTimer {
    fn start(&mut self) {
        // noop
    }

    fn elapsed(&self) -> Duration {
        self.duration
    }
}
