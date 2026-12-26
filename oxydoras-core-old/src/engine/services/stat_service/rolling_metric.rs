use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Sample {
    pub timestamp: Instant,
    pub value: f64,
}

#[derive(Debug)]
pub struct RollingMetric {
    samples: VecDeque<Sample>,
}

impl RollingMetric {

    pub fn new() -> Self {
        Self {
            samples: VecDeque::new()
        }
    }

    pub fn push(&mut self, value: f64) {

        let now = Instant::now();

        self.samples.push_back(
            Sample {
                timestamp: now,
                value,
            }
        );

        while let Some(front) = self.samples.front() {
            if now.duration_since(front.timestamp) > Duration::from_secs(60) {
                self.samples.pop_front();
            } else {
                break;
            }
        }
    }

    pub fn avg_last_seconds(&self, seconds: u64,) -> f64 {

        let now = Instant::now();

        let mut count = 0;
        let mut total = 0.0;

        for sample in &self.samples {
            if now.duration_since(sample.timestamp) <= Duration::from_secs(seconds) {
                total += sample.value;
                count += 1;
            }
        }

        if count == 0 {
            0.0
        } else {
            total / count as f64
        }

    }

}