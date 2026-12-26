use imgui::{Ui, WindowFlags};
use crate::common::formaters::Formaters;
use crate::common::resources::Resources;
use crate::engine::services::renderer_service::render_pass::imgui::gui_builders::{GameStateGuiBuilder};
use crate::engine::services::renderer_service::render_pass::imgui::scene_inspector_builder::SceneInspectorBuilder;
use crate::engine::services::stat_service::stat_dashboard::DASHBOARD_RENDERER_FRAME_MS;
use crate::frame::frame_context::FrameContext;

const TIMER_DISPLAY_ORDER: &[&str] = &[
    "Engine::all",
    "Engine::input",
    "Engine::update-fixed",
    "Engine::build-scene-view",
    "RendererService::pre-render",
    "RendererService::resize",
    "AlphaRenderer::wait-for-frame-fence",
    "AlphaRenderer::acquire-swapchain-image",
    "AlphaRenderer::upload-resources",
    "AlphaRenderer::update-uniforms",
    "AlphaRenderer::record-commands",
    "AlphaRenderer::execute-render-graph",
    "GeometryPass::execute",
    "GeometryPass::prepare-draws",
    "GeometryPass::resolve-opaque-resources",
    "GeometryPass::resolve-transparent-resources",
    "GeometryPass::prepare-indirect-commands",
    "GeometryPass::record-opaque-direct-commands",
    "GeometryPass::record-opaque-indirect-commands",
    "GeometryPass::record-transparent-direct-commands",
    "GeometryPass::record-transparent-indirect-commands",
    "ImguiPass::execute",
    "AlphaRenderer::submit-and-present",
    "RendererService::post-render",
    "Engine::execute-commands",
];

pub struct ToolbarGamestateBuilder;

impl ToolbarGamestateBuilder {

    pub fn build() -> Box<GameStateGuiBuilder> {
        Box::new(|client_context, frame_context, ui| {

            {
                ui.window("Gamestate Toolbox")
                    .size([400.0, 500.0], imgui::Condition::FirstUseEver)
                    .position([10.0, 170.0], imgui::Condition::FirstUseEver)
                    .flags(WindowFlags::NO_RESIZE)
                    .build(|| {
                        ToolbarGamestateBuilder::build_info_panel(client_context, frame_context, ui);
                        ToolbarGamestateBuilder::build_scene_inspector_button(client_context, frame_context, ui);
                    });
            }

            if ToolbarGamestateBuilder::get_show_resource_inspector(client_context) {
                SceneInspectorBuilder::raw_build(client_context, frame_context, ui);
            }

        })
    }

}

impl ToolbarGamestateBuilder {

    fn build_info_panel(_client_context: &mut Resources, frame_context: &FrameContext, ui: &Ui) {
        if let Some(snapshot) = &frame_context.stats_snapshot {
            if let Some(frame_timer) = snapshot.timers.iter().find(|timer| timer.name == DASHBOARD_RENDERER_FRAME_MS) {
                let fps = if frame_timer.avg_1s > 0.0 { 1000.0 / frame_timer.avg_1s } else { 0.0 };
                ui.text(format!("FPS : {}", fps as u64));
                ui.text(format!("Frame render time : {}", Formaters::format_ms(frame_timer.avg_1s)));
            }

            ui.separator();
            let mut timers = snapshot.timers.iter().filter(|timer| {
                timer.name != DASHBOARD_RENDERER_FRAME_MS && timer.avg_1s > 0.0
            }).collect::<Vec<_>>();
            let timer_order = |name: &str| {
                TIMER_DISPLAY_ORDER.iter().position(|known_name| *known_name == name).unwrap_or(usize::MAX)
            };
            timers.sort_by(|left, right| {
                timer_order(&left.name)
                    .cmp(&timer_order(&right.name))
                    .then_with(|| left.name.cmp(&right.name))
            });

            for timer in timers {
                ui.text(format!("{} : {}", timer.name, Formaters::format_ms(timer.avg_1s)));
            }
        }
    }

    fn build_scene_inspector_button(client_context: &mut Resources, _frame_context: &FrameContext, ui: &Ui) {
        if ui.button_with_size("Scene Inspector", [ui.content_region_avail()[0], 24.0]) {
            ToolbarGamestateBuilder::switch_show_resource_inspector(client_context);
        }
    }

}

impl ToolbarGamestateBuilder {

    fn switch_show_resource_inspector(client_context: &mut Resources) {
        let value = ToolbarGamestateBuilder::get_show_resource_inspector(client_context);
        client_context.insert(GameStateToolbarState {
            show_scene_inspector: !value
        });
    }

    fn get_show_resource_inspector(client_context: &Resources) -> bool {
        let state = client_context.get::<GameStateToolbarState>();
        if let Some(state) = state {
            return state.show_scene_inspector
        }
        false
    }

}

#[derive(Default)]
struct GameStateToolbarState {
    show_scene_inspector: bool,
}