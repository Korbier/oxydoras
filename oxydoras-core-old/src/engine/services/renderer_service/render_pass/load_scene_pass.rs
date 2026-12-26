use crate::common::error::CoreError;
use crate::engine::services::renderer_service::render_graph::pass::{
    AttachmentAccess,
    Pass,
    PassAttachment,
    PassContext,
    PassResource,
};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use std::sync::Arc;

pub struct LoadScenePass {
    output: PassResource,
    clear_color: [f32; 4],
    writes: Vec<PassAttachment>,
}

impl LoadScenePass {
    pub fn new(output: PassResource, clear_color: [f32; 4]) -> Self {
        Self {
            output,
            clear_color,
            writes: vec![
                PassAttachment { resource: output.id, access: AttachmentAccess::ColorWrite, },
            ],
        }
    }
}

impl Pass for LoadScenePass {

    fn name(&self) -> &'static str {
        "clear_color"
    }

    fn writes(&self) -> &[PassAttachment] {
        &self.writes
    }

    fn execute(&mut self, ctx: &mut PassContext) -> Result<(), CoreError> {

        let swap_chain = ctx.vk_context.swap_chain();
        let extent = swap_chain.extent2d();
        let output_image = ctx.render_graph_registry.get(self.output, ctx.frame_index);
        let color_attachment = VkRenderingAttachmentInfo::color(output_image.image_view().handle(), self.clear_color);

        let scene_view = ctx.frame_context.scene_views.first().unwrap();

        for model_object in &scene_view.models {
            if let Some(cpu_model) = ctx.asset_service.cache.get_model(&model_object.model) {
                for mesh_handle in &cpu_model.meshes {
                    let cpu_mesh = ctx.asset_service.cache.get_ready_mesh(mesh_handle);
                    let material_handle = cpu_mesh.and_then(|m| m.material_handle).unwrap();
                    ctx.gpu_resource_manager.request_mesh(mesh_handle.clone());
                    ctx.gpu_resource_manager.request_material(material_handle.clone());
                }
            }
        }

        ctx.command_buffer.begin_rendering(extent, None, &[color_attachment]);
        ctx.command_buffer.end_rendering();

        Ok(())

    }

    fn destroy(&mut self, _vk_context: Arc<VulkanContext>) {}

}
