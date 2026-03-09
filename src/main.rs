use std::time::Duration;

use crate::timer::Timer;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CostError {
    CostNegative,
}

pub struct Gpu {
    pub status: GpuStatus,
    timer: Box<dyn Timer>,
    max_cost: Option<f32>,
}

impl Gpu {
    pub fn new(timer: Box<dyn Timer>, max_cost: Option<f32>) -> Self {
        Self {
            status: GpuStatus::Idle,
            timer,
            max_cost,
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

    pub fn calc_time(&self) -> Duration {
        self.timer.elapsed()
    }

    pub fn calc_cost(&self, hourly_rate: f32) -> Result<f32, CostError> {
        if hourly_rate < 0.0 {
            return Err(CostError::CostNegative);
        }

        let cost = self.timer.elapsed().as_secs_f32() / (60.0 * 60.0) * hourly_rate;

        if let Some(limit) = self.max_cost
            && cost > limit
        {
            Ok(limit)
        } else {
            Ok(cost)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::timer::FakeTimer;

    use super::*;

    fn setup() -> Gpu {
        let timer = FakeTimer::new(Duration::from_secs(1));
        Gpu::new(Box::new(timer), None)
    }

    #[test]
    fn gpu_starts_idle() {
        let gpu = setup();

        assert_eq!(gpu.status, GpuStatus::Idle);
    }

    #[test]
    fn start_sets_status() {
        let mut gpu = setup();

        gpu.start().unwrap();

        assert_eq!(gpu.status, GpuStatus::IsRunning);
    }

    #[test]
    fn stop_sets_status() {
        let mut gpu = setup();

        gpu.start().unwrap();
        gpu.stop().unwrap();

        assert_eq!(gpu.status, GpuStatus::Idle);
    }

    #[test]
    fn start_on_isrunning_returns_error() {
        let mut gpu = setup();

        gpu.start().unwrap();
        let res = gpu.start();

        assert_eq!(res, Err(GpuError::AlreadyRunning));
    }

    #[test]
    fn stop_on_idle_returns_error() {
        let mut gpu = setup();

        let res = gpu.stop();

        assert_eq!(res, Err(GpuError::NotRunning));
    }

    #[test]
    fn calculates_time_correctly() {
        let timer = FakeTimer::new(Duration::from_secs(1));
        let mut gpu = Gpu::new(Box::new(timer), None);

        gpu.start().unwrap();
        gpu.stop().unwrap();

        let time = gpu.calc_time();

        assert_eq!(time, Duration::from_secs(1));
    }

    #[test]
    fn calculates_cost_correctly() {
        let timer = FakeTimer::new(Duration::from_hours(2));
        let mut gpu = Gpu::new(Box::new(timer), None);

        gpu.start().unwrap();
        gpu.stop().unwrap();

        let cost = gpu.calc_cost(3.0).unwrap();

        assert_eq!(cost, 3.0 * 2.0);
    }

    #[test]
    fn calculate_cost_returns_error_on_negative_rate() {
        let timer = FakeTimer::new(Duration::from_hours(2));
        let mut gpu = Gpu::new(Box::new(timer), None);

        gpu.start().unwrap();
        gpu.stop().unwrap();

        let cost = gpu.calc_cost(-3.0);

        assert_eq!(cost, Err(CostError::CostNegative));
    }

    #[test]
    fn calculate_cost_returns_max_cost_on_limit() {
        let timer = FakeTimer::new(Duration::from_hours(2));
        let mut gpu = Gpu::new(Box::new(timer), Some(5.0));

        gpu.start().unwrap();
        gpu.stop().unwrap();

        let cost = gpu.calc_cost(3.0).unwrap();

        assert_eq!(cost, 5.0);
    }
}

fn main() {
    println!("To run tests: cargo test");
}
