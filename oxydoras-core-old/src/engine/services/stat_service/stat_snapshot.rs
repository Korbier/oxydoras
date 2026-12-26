#[derive(Clone)]
pub struct GaugeSnapshot {
    pub name: String,
    pub current: f64,
    pub avg_1s: f64,
    pub avg_60s: f64,
}

#[derive(Clone)]
pub struct CounterSnapshot {
    pub name: String,
    pub total: u64,
}

#[derive(Clone)]
pub struct TimerSnapshot {
    pub name: String,
    pub avg_1s: f64,
    pub avg_60s: f64,
}

pub struct StatsSnapshot {
    pub gauges: Vec<GaugeSnapshot>,
    pub counters: Vec<CounterSnapshot>,
    pub timers: Vec<TimerSnapshot>,
}