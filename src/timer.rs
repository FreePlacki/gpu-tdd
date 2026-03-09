use std::time::{Duration, Instant};

pub trait Timer {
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
    fn elapsed(&self) -> Duration {
        self.duration
    }
}
