use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::Arc;
use crate::engine::services::stat_service::metrics::{Counter, Gauge, ScopedTimer, TimerMetric};
use crate::engine::services::stat_service::stat_snapshot::{CounterSnapshot, GaugeSnapshot, StatsSnapshot, TimerSnapshot};

#[derive(Debug)]
pub struct StatsService {
    gauges: Mutex<HashMap<String, Gauge>>,
    counters: Mutex<HashMap<String, Counter>>,
    timers: Mutex<HashMap<String, TimerMetric>>,
}

impl StatsService {

    pub fn new() -> Arc<Self> {

        Arc::new(
            Self {
                gauges: Mutex::new(HashMap::new()),
                counters: Mutex::new(HashMap::new()),
                timers: Mutex::new(HashMap::new()),
            }
        )

    }

    pub fn set_gauge(&self, name: &str, value: f64,) {
        let mut gauges = self.gauges.lock().unwrap();
        gauges
            .entry(name.to_string())
            .or_insert_with(Gauge::new)
            .set(value);
    }

    pub fn increment( &self, name: &str, amount: u64,) {
        let mut counters =
            self.counters.lock().unwrap();
        counters
            .entry(name.to_string())
            .or_insert_with(Counter::new)
            .increment(amount);
    }

    pub fn record_timer(&self, name: &str, duration_ms: f64,) {
        let mut timers =
            self.timers.lock().unwrap();
        timers
            .entry(name.to_string())
            .or_insert_with(TimerMetric::new)
            .push_ms(duration_ms);
    }

    pub fn scoped_timer(self: &Arc<Self>, name: &str,) -> ScopedTimer {
        ScopedTimer::new(
            self.clone(),
            name.to_string(),
        )
    }

    pub fn snapshot(&self,) -> StatsSnapshot {
        let gauges = {
            let gauges = self.gauges.lock().unwrap();
            gauges.iter()
                .map(|(name, gauge)| {
                    GaugeSnapshot {
                        name: name.clone(),
                        current: gauge.current(),
                        avg_1s: gauge.avg_1s(),
                        avg_60s: gauge.avg_60s(),
                    }
                })
                .collect()
        };

        let counters = {
            let counters = self.counters.lock().unwrap();
            counters.iter()
                .map(|(name, counter)| {
                    CounterSnapshot {
                        name: name.clone(),
                        total: counter.total(),
                    }
                })
                .collect()
        };

        let timers = {
            let timers = self.timers.lock().unwrap();
            timers.iter()
                .map(|(name, timer)| {
                    TimerSnapshot {
                        name: name.clone(),
                        avg_1s: timer.avg_1s(),
                        avg_60s: timer.avg_60s(),
                    }
                })
                .collect()
        };

        StatsSnapshot {
            gauges,
            counters,
            timers,
        }

    }

}