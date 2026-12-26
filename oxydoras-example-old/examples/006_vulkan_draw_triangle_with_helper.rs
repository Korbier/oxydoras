use std::path::Path;
use std::sync::Arc;
use tracing::Level;
use tracing_subscriber::{filter, fmt};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use oxydoras_core::application::application::Application;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::renderer_service::renderer_trait::RendererTrait;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_example::example_game_state::ExampleGameState;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_core::engine::services::renderer_service::renderer_resource::RendererResource;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_example::example_renderer_helper::RendererHelper;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkImageLayout};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::engine::pipeline::managed_pipeline::{ManagedPipeline, ManagedPipelineDescription};
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::{ManagedPipelineLayout, ManagedPipelineLayoutDescription};
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;

pub const VULKAN_LIB_NAME: &str = "./thirdparty/VulkanRT-X64-1.4.357.0-Components/x64/vulkan-1.dll";
pub const SHADER_VERTEX: &str = "./oxydoras-example/resources/006_vulkan_draw_triangle_with_helper/shader.vert.spv";
pub const SHADER_FRAGMENT: &str = "./oxydoras-example/resources/006_vulkan_draw_triangle_with_helper/shader.frag.spv";

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    let file_appender = tracing_appender::rolling::never("logs", "engine-example-006.log",);
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    tracing_subscriber::registry()
        .with(fmt::Layer::default().with_writer(non_blocking))
        .with(
            filter::Targets::new()
            .with_target("oxydoras_vulkan", Level::TRACE)
            .with_target("oxydoras_core", Level::TRACE)
        )
        .init();

    Application::new(
        Path::new("oxydoras-example/resources/config-default.toml"),
        Box::new(ExampleGameState{}),
        Box::new(TriangleRenderer::new())
    )?.run()

}

struct TriangleRenderer {
    renderer_helper: RendererHelper,
    pipeline_layout: RendererResource<ManagedPipelineLayout>,
    pipeline: RendererResource<ManagedPipeline>,
}

impl TriangleRenderer {

    pub fn new() -> Self {
        TriangleRenderer {
            renderer_helper: RendererHelper::new(),
            pipeline_layout: RendererResource::new(),
            pipeline: RendererResource::new(),
        }
    }

}

impl RendererTrait for TriangleRenderer {

    fn setup(&mut self, vulkan_context: Arc<VulkanContext>, _asset_service: &AssetService) -> Result<(), CoreError> {

        self.renderer_helper.setup(vulkan_context.clone())?;

        let pipeline_layout = ManagedPipelineLayout::new(vulkan_context.clone(), &ManagedPipelineLayoutDescription::default()).map_err(|err| CoreError::VulkanError(err))?;

        let pipeline = ManagedPipeline::new(vulkan_context.clone(), &pipeline_layout, &ManagedPipelineDescription {
            extent: vulkan_context.swap_chain().extent2d().clone(),
            shaders: vec![
                (SHADER_VERTEX, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                (SHADER_FRAGMENT, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)
            ],
            color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
            rendering_color_attachment_formats: &[vulkan_context.swap_chain().format()],
            ..Default::default()
        }).map_err(|err| CoreError::VulkanError(err))?;

        self.pipeline_layout.init(pipeline_layout);
        self.pipeline.init(pipeline);

        Ok(())

    }

    fn destroy(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {

        if let Some(p) = self.pipeline.take() {
            p.destroy();
        }

        if let Some(p) = self.pipeline_layout.take() {
            p.destroy();
        }

        self.renderer_helper.destroy(vulkan_context)?;

        Ok(())

    }

    fn resize(&mut self, vulkan_context: Arc<VulkanContext>, new_extent: &VkExtent2D) -> Result<(), CoreError> {
        Ok(())
    }

    fn render(&mut self, vulkan_context: Arc<VulkanContext>, vk_renderer: &mut VulkanRenderer, _asset_service: &AssetService, _frame_context: &mut FrameContext) -> Result<(), CoreError> {

        let image_index = self.renderer_helper.wait_and_acquire(vk_renderer);

        let swap_chain = vulkan_context.swap_chain();
        let swap_chain_image = swap_chain.image(image_index as _);
        let extent2d = swap_chain.extent2d();
        let command_buffer = self.renderer_helper.command_buffer();

        let pipeline = self.pipeline.get();

        let rendering_attachment = VkRenderingAttachmentInfo::color(swap_chain_image.image_view().handle(), [0.0,0.0,0.0,0.0]);

        command_buffer.reset().map_err(CoreError::VulkanError)?;
        command_buffer.begin().map_err(CoreError::VulkanError)?;
        command_buffer.transition_image_layout(swap_chain_image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        command_buffer.begin_rendering(extent2d, None, &[rendering_attachment]);

        command_buffer.bind_graphic_pipeline(&pipeline);
        command_buffer.set_viewport_and_scissor(extent2d);
        command_buffer.draw(3, 1, 0, 0);

        command_buffer.end_rendering();
        command_buffer.transition_image_layout(swap_chain_image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        command_buffer.end().map_err(CoreError::VulkanError)?;

        self.renderer_helper.present_and_next(vk_renderer, image_index)?;

        Ok(())

    }

}
