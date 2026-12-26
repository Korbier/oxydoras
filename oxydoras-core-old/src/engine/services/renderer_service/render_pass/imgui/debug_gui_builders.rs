use crate::engine::services::renderer_service::render_pass::imgui::gui_builders::GameStateGuiBuilder;
use crate::engine::services::stat_service::stat_dashboard::DASHBOARD_RENDERER_FRAME_MS;
use crate::common::formaters::Formaters;
use crate::engine::services::stat_service::stat_snapshot::{GaugeSnapshot, TimerSnapshot};

pub struct GuiBuilders;

impl GuiBuilders {

    pub fn demo_window() -> Box<GameStateGuiBuilder> {
        Box::new(|_, _, ui| {
            ui.show_demo_window(&mut true)
        })
    }

    pub fn stats_window() -> Box<GameStateGuiBuilder> {
        Box::new(|_, frame_context, ui| {
            ui.window("Statistics")
                .size([320.0, 320.0], imgui::Condition::FirstUseEver)
                .position([10.0, 10.0], imgui::Condition::FirstUseEver)
                .build(|| {

                    if let Some(snapshot) = &frame_context.stats_snapshot {

                        if let Some(frame_timer) = snapshot.timers.iter().find(|timer| timer.name == DASHBOARD_RENDERER_FRAME_MS) {
                            let fps = if frame_timer.avg_1s > 0.0 { 1000.0 / frame_timer.avg_1s } else { 0.0 };
                            ui.text(format!("FPS : {:<4.2}", fps));
                        }

                        for gauge in &snapshot.gauges.iter().filter(|gauge| gauge.current > 0.0).collect::<Vec<&GaugeSnapshot>>() {
                            ui.text(format!("{} : {:>}", gauge.name, gauge.current));
                        }

                        for timer in &snapshot.timers.iter().filter(|timer| timer.avg_1s > 0.0).collect::<Vec<&TimerSnapshot>>() {
                            ui.text(format!("{} : {:>}", timer.name, Formaters::format_ms(timer.avg_1s)));
                        }

                    }


                });
        })
    }

}