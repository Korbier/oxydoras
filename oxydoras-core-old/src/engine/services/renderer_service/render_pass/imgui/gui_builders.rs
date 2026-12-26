use imgui::Ui;
use crate::common::resources::Resources;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use crate::frame::frame_context::FrameContext;

pub type GameStateGuiBuilder = dyn Fn(&mut Resources, &mut FrameContext, &Ui);
pub type RendererGuiBuilder = dyn Fn(&mut Resources, &AssetService, &mut GpuResourceManager, &Ui);

pub fn gamestate_composite(builders: Vec<Box<GameStateGuiBuilder>>) -> Box<GameStateGuiBuilder> {
    Box::new(move |client_context, frame_context, ui| {
        for builder in &builders {
            builder(client_context, frame_context, ui);
        }
    })
}

pub fn renderer_composite(builders: Vec<Box<RendererGuiBuilder>>) -> Box<RendererGuiBuilder> {
    Box::new(move |client_context, asset_service, gpu_resource_manager, ui| {
        for builder in &builders {
            builder(client_context, asset_service, gpu_resource_manager, ui);
        }
    })
}