#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuStatus {
    Idle,
    IsRunning,
}

pub struct Gpu {
    pub status: GpuStatus,
}

impl Gpu {
    pub fn new() -> Self {
        Self {
            status: GpuStatus::Idle,
        }
    }

    pub fn start(&mut self) {
        self.status = GpuStatus::IsRunning;
    }

    pub fn stop(&mut self) {
        self.status = GpuStatus::Idle;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_starts_idle() {
        let gpu = Gpu::new();

        assert_eq!(gpu.status, GpuStatus::Idle);
    }

    #[test]
    fn start_sets_status() {
        let mut gpu = Gpu::new();

        gpu.start();

        assert_eq!(gpu.status, GpuStatus::IsRunning);
    }

    #[test]
    fn stop_sets_status() {
        let mut gpu = Gpu::new();

        gpu.stop();

        assert_eq!(gpu.status, GpuStatus::Idle);
    }
}
