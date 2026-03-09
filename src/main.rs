use std::time::Duration;

use crate::{cost_calculator::{CostCalculator, CostError}, timer::Timer};

mod timer;
mod cost_calculator;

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
    timer: Box<dyn Timer>,
    cost_calculator: CostCalculator,
}

impl Gpu {
    pub fn new(timer: Box<dyn Timer>, cost_calculator: CostCalculator) -> Self {
        Self {
            status: GpuStatus::Idle,
            timer,
            cost_calculator,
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

    pub fn calc_cost(&self) -> Result<f32, CostError> {
        self.cost_calculator.calc_cost(self.timer.elapsed())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::timer::FakeTimer;

    use super::*;

    fn setup() -> Gpu {
        let timer = FakeTimer::new(Duration::from_secs(1));
        let calculator = CostCalculator::default();
        Gpu::new(Box::new(timer), calculator)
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
        let mut gpu = Gpu::new(Box::new(timer), CostCalculator::default());

        gpu.start().unwrap();
        gpu.stop().unwrap();

        let time = gpu.calc_time();

        assert_eq!(time, Duration::from_secs(1));
    }

    #[test]
    fn calculates_cost_correctly() {
        let timer = FakeTimer::new(Duration::from_hours(2));
        let mut gpu = Gpu::new(Box::new(timer), CostCalculator::new(10.0, 3.0));

        gpu.start().unwrap();
        gpu.stop().unwrap();

        let cost = gpu.calc_cost().unwrap();

        assert_eq!(cost, 3.0 * 2.0);
    }

    #[test]
    fn calculate_cost_returns_error_on_negative_rate() {
        let timer = FakeTimer::new(Duration::from_hours(2));
        let mut gpu = Gpu::new(Box::new(timer), CostCalculator::new(5.0, -1.0));

        gpu.start().unwrap();
        gpu.stop().unwrap();

        let cost = gpu.calc_cost();

        assert_eq!(cost, Err(CostError::CostNegative));
    }

    #[test]
    fn calculate_cost_returns_max_cost_on_limit() {
        let timer = FakeTimer::new(Duration::from_hours(2));
        let mut gpu = Gpu::new(Box::new(timer), CostCalculator::new(5.0, 3.0));

        gpu.start().unwrap();
        gpu.stop().unwrap();

        let cost = gpu.calc_cost().unwrap();

        assert_eq!(cost, 5.0);
    }
}

fn main() {
    println!("To run tests: cargo test");
}
