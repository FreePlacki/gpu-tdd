mod timer;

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
        if self.status == GpuStatus::IsRunning {
            return Err(GpuError::AlreadyRunning);
        }

        self.status = GpuStatus::IsRunning;
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), GpuError> {
        if self.status == GpuStatus::Idle {
            return Err(GpuError::NotRunning);
        }

        self.status = GpuStatus::Idle;
        Ok(())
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

        gpu.start().unwrap();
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
