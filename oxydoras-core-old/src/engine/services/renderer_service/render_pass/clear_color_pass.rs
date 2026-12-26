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

pub struct ClearColorPass {
    output: PassResource,
    clear_color: [f32; 4],
    writes: Vec<PassAttachment>,
}

impl ClearColorPass {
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

impl Pass for ClearColorPass {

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

        ctx.command_buffer.begin_rendering(extent, None, &[color_attachment]);
        ctx.command_buffer.end_rendering();

        Ok(())

    }

    fn destroy(&mut self, _vk_context: Arc<VulkanContext>) {}

}
