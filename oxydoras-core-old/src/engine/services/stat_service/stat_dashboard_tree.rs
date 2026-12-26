use std::collections::BTreeMap;
use std::io::Stdout;
use crossterm::style::Color;
use crate::engine::services::stat_service::stat_dashboard::ConsoleDashboard;
use crate::common::formaters::Formaters;
use crate::engine::services::stat_service::stat_snapshot::{CounterSnapshot, GaugeSnapshot, TimerSnapshot};

pub struct MetricNode<T> {
    pub name: String,
    pub metric: Option<T>,
    pub children: BTreeMap<String, MetricNode<T>>,
}

impl<T> MetricNode<T> {

    pub fn new(name: impl Into<String>) -> Self {
        let root = MetricNode {
            name: name.into(),
            metric: None,
            children: BTreeMap::new(),
        };
        root
    }

    pub fn insert(&mut self, path: &str, metric: T,) {
        let mut node = self;
        let parts = path.split("::");
        for part in parts {
            node = node.children
                    .entry(part.to_string())
                    .or_insert_with(|| {
                        MetricNode {
                            name: part.to_string(),
                            metric: None,
                            children: BTreeMap::new(),
                        }
                    });
        }
        node.metric = Some(metric);
    }

    pub fn draw_timers(stdout: &mut Stdout, width: u16, node: &MetricNode<TimerSnapshot>, depth: usize,) {

        let indent = "  ".repeat(depth);

        if let Some(timer) = &node.metric {
            ConsoleDashboard::metric_line_color(stdout, width, &*format!("{}{}", indent, node.name), &*Formaters::format_ms(timer.avg_1s), Color::White);
        } else {
            println!("{}", ConsoleDashboard::left_aligned_line(width, &*format!("{}{}", indent, node.name)));
        }

        for child in node.children.values() {
            MetricNode::<TimerSnapshot>::draw_timers(stdout, width, child, depth + 1,);
        }

    }

    pub fn draw_gauges(stdout: &mut Stdout, width: u16, node: &MetricNode<GaugeSnapshot>, depth: usize,) {

        let indent = "  ".repeat(depth);

        if let Some(gauge) = &node.metric {
            if gauge.current > 0.0 {
                let value = if gauge.name.contains("Memory") {
                    &*Formaters::format_bytes(gauge.current as u64)
                } else {
                    &*format!("{:.2}", gauge.current)
                };
                ConsoleDashboard::metric_line_color(stdout, width, &*format!("{}{}", indent, node.name), value, Color::White);
            }
        } else {
            println!("{}", ConsoleDashboard::left_aligned_line(width, &*format!("{}{}", indent, node.name)));
        }

        for child in node.children.values() {
            MetricNode::<GaugeSnapshot>::draw_gauges(stdout, width, child, depth + 1,);
        }

    }

    pub fn draw_counters(stdout: &mut Stdout, width: u16, node: &MetricNode<CounterSnapshot>, depth: usize,) {

        let indent = "  ".repeat(depth);

        if let Some(counter) = &node.metric {
            if counter.total > 0 {
                ConsoleDashboard::metric_line_color(stdout, width, &*format!("{}{}", indent, node.name), &*Formaters::format_number(counter.total), Color::White);
            }
        } else {
            println!("{}", ConsoleDashboard::left_aligned_line(width, &*format!("{}{}", indent, node.name)));
        }

        for child in node.children.values() {
            MetricNode::<CounterSnapshot>::draw_counters(stdout, width, child, depth + 1,);
        }

    }

}