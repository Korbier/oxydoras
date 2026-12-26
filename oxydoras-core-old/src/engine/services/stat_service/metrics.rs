use std::sync::Arc;
use std::time::Instant;
use crate::engine::services::stat_service::rolling_metric::RollingMetric;
use crate::engine::services::stat_service::stat_service::StatsService;

#[derive(Debug)]
pub struct Gauge {
    current: f64,
    history: RollingMetric,
}

impl Gauge {

    pub fn new() -> Self {
        Self {
            current: 0.0,
            history: RollingMetric::new(),
        }
    }

    pub fn set(&mut self, value: f64,) {
        self.current = value;
        self.history.push(value);
    }

    pub fn current(&self) -> f64 {
        self.current
    }

    pub fn avg_1s(&self) -> f64 {
        self.history.avg_last_seconds(1)
    }

    pub fn avg_60s(&self) -> f64 {
        self.history.avg_last_seconds(60)
    }

}

#[derive(Debug)]
pub struct Counter {
    total: u64,
}

impl Counter {

    pub fn new() -> Self {
        Self {
            total: 0,
        }
    }

    pub fn increment(&mut self, amount: u64,) {
        self.total += amount;
    }

    pub fn total(&self) -> u64 {
        self.total
    }

}

#[derive(Debug)]
pub struct TimerMetric {
    history: RollingMetric,
}

impl TimerMetric {

    pub fn new() -> Self {
        Self {
            history: RollingMetric::new(),
        }
    }

    pub fn push_ms(&mut self, duration_ms: f64,) {
        self.history.push(duration_ms);
    }

    pub fn avg_1s(&self) -> f64 {
        self.history.avg_last_seconds(1)
    }

    pub fn avg_60s(&self) -> f64 {
        self.history.avg_last_seconds(60)
    }

}

#[derive(Debug)]
pub struct ScopedTimer {
    start: Instant,
    metric_name: String,
    stats_service: Arc<StatsService>,
}

impl ScopedTimer {

    pub fn new(stats_service: Arc<StatsService>, metric_name: String,) -> Self {
        Self {
            start: Instant::now(),
            metric_name,
            stats_service,
        }
    }

}

impl Drop for ScopedTimer {

    fn drop(&mut self) {
        let elapsed_ms = self.start.elapsed().as_secs_f64() * 1000.0;
        self.stats_service.record_timer(&self.metric_name, elapsed_ms,);
    }

}