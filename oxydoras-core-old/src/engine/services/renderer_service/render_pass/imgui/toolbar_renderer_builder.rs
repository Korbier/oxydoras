use imgui::{Ui, WindowFlags};
use crate::common::resources::Resources;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use crate::engine::services::renderer_service::render_pass::imgui::gui_builders::RendererGuiBuilder;
use crate::engine::services::renderer_service::render_pass::imgui::resource_inspector_builder::ResourceInspectorBuilder;

pub struct ToolbarRendererBuilder;

impl ToolbarRendererBuilder {

    pub fn build() -> Box<RendererGuiBuilder> {
        Box::new(|client_context, asset_service, gpu_resource_manager, ui| {

            {
                ui.window("Renderer Toolbox")
                    .size([200.0, 150.0], imgui::Condition::FirstUseEver)
                    .position([10.0, 10.0], imgui::Condition::FirstUseEver)
                    .flags(WindowFlags::NO_RESIZE | WindowFlags::NO_SCROLLBAR)
                    .build(|| {
                        ToolbarRendererBuilder::build_resource_inspector_button(client_context, asset_service, gpu_resource_manager, ui);
                    });
            }

            if ToolbarRendererBuilder::get_show_resource_inspector(client_context) {
                ResourceInspectorBuilder::raw_build(client_context, asset_service, gpu_resource_manager, ui);
            }

        })
    }

}

impl ToolbarRendererBuilder {

    fn build_resource_inspector_button(client_context: &mut Resources, _asset_service: &AssetService, _gpu_resource_manager: &mut GpuResourceManager, ui: &Ui) {
        if ui.button_with_size("Resource Inspector", [ui.content_region_avail()[0], 24.0]) {
            ToolbarRendererBuilder::switch_show_resource_inspector(client_context);
        }
    }

}

impl ToolbarRendererBuilder {

    fn switch_show_resource_inspector(client_context: &mut Resources) {
        let value = ToolbarRendererBuilder::get_show_resource_inspector(client_context);
        client_context.insert(RendererToolbarState {
            show_resource_inspector: !value
        });
    }

    fn get_show_resource_inspector(client_context: &Resources) -> bool {
        let state = client_context.get::<RendererToolbarState>();
        if let Some(state) = state {
            return state.show_resource_inspector
        }
        false
    }

}

#[derive(Default)]
struct RendererToolbarState {
    show_resource_inspector: bool,
}
