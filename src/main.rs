#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuStatus {
    Idle,
    IsRunning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuError {
    AlreadyRunning,
    NotRunning,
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

    pub fn start(&mut self) -> Result<(), GpuError> {
        self.status = GpuStatus::IsRunning;
        todo!()
    }

    pub fn stop(&mut self) -> Result<(), GpuError> {
        self.status = GpuStatus::Idle;
        todo!()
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

        gpu.start().unwrap();

        assert_eq!(gpu.status, GpuStatus::IsRunning);
    }

    #[test]
    fn stop_sets_status() {
        let mut gpu = Gpu::new();

        gpu.stop().unwrap();

        assert_eq!(gpu.status, GpuStatus::Idle);
    }

    #[test]
    fn start_on_isrunning_returns_error() {
        let mut gpu = Gpu::new();

        gpu.start().unwrap();
        let res = gpu.start();

        assert_eq!(res, Err(GpuError::AlreadyRunning));
    }

    #[test]
    fn stop_on_idle_returns_error() {
        let mut gpu = Gpu::new();

        let res = gpu.stop();

        assert_eq!(res, Err(GpuError::NotRunning));
    }
}
