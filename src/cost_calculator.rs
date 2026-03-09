use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CostError {
    CostNegative,
}

pub struct CostCalculator {
    limit: Option<f32>,
    hourly_rate: f32,
}

impl CostCalculator {
    pub fn new(limit: f32, hourly_rate: f32) -> Self {
        Self {
            limit: Some(limit),
            hourly_rate,
        }
    }

    pub fn calc_cost(&self, elapsed: Duration) -> Result<f32, CostError> {
        if self.hourly_rate < 0.0 {
            return Err(CostError::CostNegative);
        }

        let cost = elapsed.as_secs_f32() / (60.0 * 60.0) * self.hourly_rate;

        if let Some(limit) = self.limit
            && cost > limit
        {
            Ok(limit)
        } else {
            Ok(cost)
        }
    }
}

impl Default for CostCalculator {
    fn default() -> Self {
        Self {
            limit: None,
            hourly_rate: 1.0,
        }
    }
}
