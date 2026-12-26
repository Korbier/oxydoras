use std::time::Duration;
use crate::engine::services::renderer_service::render_pass::imgui::gui_builders::GameStateGuiBuilder;
use crate::engine::services::stat_service::stat_snapshot::StatsSnapshot;
use crate::frame::command_queues::CommandQueues;
use crate::frame::views::input_view::InputView;
use crate::frame::views::scene_view::SceneView;

pub struct FrameContext {

    //
    // Timing
    //
    pub frame_index: u64,
    pub frame_time: Duration,
    pub interpolation_alpha: f32,

    // Input
    pub input: InputView,

    // Commandes émises durant la frame
    pub commands: CommandQueues,

    // Données produites pour le renderer
    pub scene_views: Vec<SceneView>,

    // Statistique snapshot
    pub stats_snapshot: Option<StatsSnapshot>,

    // GUI Builder
    pub gui_builder: Option<Box<GameStateGuiBuilder>>,

}

impl FrameContext {

    pub fn new(frame_index: u64, frame_time: Duration, input: InputView,) -> Self {
        Self {
            frame_index,
            frame_time,
            interpolation_alpha: 0.0,
            input,
            commands: CommandQueues::default(),
            scene_views: Vec::new(),
            stats_snapshot: None,
            gui_builder: None,
        }
    }
}

impl FrameContext {

    pub fn set_interpolation_alpha(&mut self, alpha: f32,) {
        self.interpolation_alpha = alpha.clamp(0.0, 1.0);
    }

    pub fn add_scene_view(&mut self, scene_view: SceneView,) {
        self.scene_views.push(scene_view);
    }

    pub fn set_gui_builder(&mut self, gui_builder: Box<GameStateGuiBuilder>) {
        self.gui_builder = Some(gui_builder);
    }

}