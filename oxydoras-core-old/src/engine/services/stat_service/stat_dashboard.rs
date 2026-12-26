use std::io::{stdout, Stdout, Write};
use std::time::{Duration, Instant};
use crossterm::cursor::MoveTo;
use crossterm::execute;
use crossterm::terminal;
use crossterm::style::{Color, Print, ResetColor, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType};
use crate::engine::services::stat_service::stat_dashboard_tree::MetricNode;
use crate::common::formaters::Formaters;
use crate::engine::services::stat_service::stat_snapshot::{CounterSnapshot, GaugeSnapshot, StatsSnapshot, TimerSnapshot};

pub const DASHBOARD_RENDERER_FRAME_MS: &str = "Engine::render";

pub struct ConsoleDashboard {
    last_refresh: Instant,
}

impl ConsoleDashboard {

    pub fn new() -> Self {
        Self {
            last_refresh: Instant::now(),
        }
    }

    pub fn render(&mut self, snapshot: &StatsSnapshot,) {

        if self.last_refresh.elapsed() < Duration::from_millis(500) {
            return;
        }
        self.last_refresh = Instant::now();

        let mut stdout = stdout();
        let (width, _) = terminal::size().unwrap();

        let width = width / 3;

        execute!(stdout, MoveTo(0, 0), Clear(ClearType::All)).unwrap();

        println!("{}", ConsoleDashboard::top_border(width));
        println!("{}", ConsoleDashboard::centered_line(width, "OXYDORAS ENGINE DASHBOARD"));
        println!("{}", ConsoleDashboard::middle_border(width));
        if let Some(frame_timer) = snapshot.timers.iter().find(|timer| timer.name == DASHBOARD_RENDERER_FRAME_MS)
        {
            let fps = if frame_timer.avg_1s > 0.0 { 1000.0 / frame_timer.avg_1s } else { 0.0 };
            let color = ConsoleDashboard::format_fps(fps);
            ConsoleDashboard::metric_line_color(&mut stdout, width, "FPS (Frame time)", &format!("{:>12.2} ({:>8})", fps, Formaters::format_ms(frame_timer.avg_1s)), color);
        }

        let mut tree = MetricNode::new("Gauges");
        for gauge in &snapshot.gauges {
            tree.insert(&gauge.name, gauge.clone());
        }

        MetricNode::<GaugeSnapshot>::draw_gauges(&mut stdout, width, &tree, 0);

        let mut tree = MetricNode::new("Timers");
        for timer in &snapshot.timers {
            tree.insert(&timer.name, timer.clone());
        }

        MetricNode::<TimerSnapshot>::draw_timers(&mut stdout, width, &tree, 0);

        let mut tree = MetricNode::new("Counters");
        for counter in &snapshot.counters {
            tree.insert(&counter.name, counter.clone());
        }

        MetricNode::<CounterSnapshot>::draw_counters(&mut stdout, width, &tree, 0);

        println!("{}", ConsoleDashboard::bottom_border(width));

        stdout.flush().unwrap();

    }

}

impl ConsoleDashboard {

    pub fn top_border(width: u16) -> String {
        format!("╔{}╗", "═".repeat(width as usize - 2))
    }

    pub fn middle_border(width: u16) -> String {
        format!("╟{}╢", "═".repeat(width as usize - 2))
    }

    pub fn bottom_border(width: u16) -> String {
        format!("╚{}╝", "═".repeat(width as usize - 2))
    }

    pub fn centered_line(width: u16, text: &str,) -> String {
        let inner_width = width as usize - 2;
        format!("║{:^inner_width$}║", text)
    }

    pub fn left_aligned_line(width: u16, text: &str,) -> String {
        let inner_width = width as usize - 2;
        format!("║{:<inner_width$}║", text)
    }

    pub fn metric_line_color(stdout: &mut Stdout, width: u16, name: &str, value: &str, color: Color, ) {
        let value_width = 24;
        let name_width = width as usize - value_width - 4;
        execute!(stdout, Print("║ ")).unwrap();
        execute!(stdout, Print(format!("{:<name_width$}", name))).unwrap();
        execute!(stdout, SetForegroundColor(color)).unwrap();
        execute!(stdout, Print(format!("{:>value_width$}", value))).unwrap();
        execute!(stdout, ResetColor).unwrap();
        execute!(stdout, Print(" ║\n")).unwrap();
    }

}

impl ConsoleDashboard {

    pub fn format_fps(fps: f64) -> Color {
        if fps >= 60.0 {
            Color::Green
        }
        else if fps >= 30.0 {
            Color::Yellow
        }
        else {
            Color::Red
        }
    }


    pub fn progress_bar(width: usize, ratio: f32,) -> String {

        let filled = (width as f32 * ratio).round() as usize;

        let mut result = String::new();

        for _ in 0..filled {
            result.push('█');
        }

        for _ in filled..width {
            result.push('░');
        }

        result

    }

}

