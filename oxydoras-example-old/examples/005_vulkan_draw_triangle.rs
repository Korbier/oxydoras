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
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkAttachmentLoadOp, VkAttachmentStoreOp, VkCommandBufferLevel, VkImageLayout};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::command::managed_command_pool::{ManagedCommandPool, ManagedCommandPoolDescription};
use oxydoras_core::engine::services::renderer_service::frame_in_flight_manager::FrameInFlightManager;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use oxydoras_vulkan::engine::pipeline::managed_pipeline::{ManagedPipeline, ManagedPipelineDescription};
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::{ManagedPipelineLayout, ManagedPipelineLayoutDescription};
use oxydoras_vulkan::engine::sync::managed_fence::{ManagedFence};
use oxydoras_vulkan::engine::sync::managed_semaphore::{ManagedSemaphore, ManagedSemaphoreDescription};
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;

pub const VULKAN_LIB_NAME: &str = "./thirdparty/VulkanRT-X64-1.4.357.0-Components/x64/vulkan-1.dll";
pub const SHADER_VERTEX: &str = "./oxydoras-example/resources/005_vulkan_draw_triangle/shader.vert.spv";
pub const SHADER_FRAGMENT: &str = "./oxydoras-example/resources/005_vulkan_draw_triangle/shader.frag.spv";

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    let file_appender = tracing_appender::rolling::never("logs", "engine-example-005.log",);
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

#[derive(Debug)]
struct RenderFrame {
    command_buffer: ManagedCommandBuffer,
    fence: ManagedFence,
    semaphore_acquired: ManagedSemaphore,
    semaphore_rendered: ManagedSemaphore
}

struct TriangleRenderer {
    pipeline_layout: RendererResource<ManagedPipelineLayout>,
    pipeline: RendererResource<ManagedPipeline>,
    command_pool: RendererResource<ManagedCommandPool>,
    frames: RendererResource<FrameInFlightManager<RenderFrame>>
}

impl TriangleRenderer {

    pub fn new() -> Self {
        TriangleRenderer {
            pipeline_layout: RendererResource::new(),
            pipeline: RendererResource::new(),
            frames: RendererResource::new(),
            command_pool: RendererResource::new(),
        }
    }

}

impl RendererTrait for TriangleRenderer {

    fn setup(&mut self, vulkan_context: Arc<VulkanContext>, _asset_service: &AssetService) -> Result<(), CoreError> {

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

        let command_pool = ManagedCommandPool::new(vulkan_context.clone(), ManagedCommandPoolDescription::new(vulkan_context.physical_device_selection().queue_indices.graphics_family)).map_err(|err| CoreError::VulkanError(err))?;
        self.command_pool.init(command_pool);

        let mut command_buffers = self.command_pool.get().allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, vulkan_context.swap_chain().swap_chain_image_count(),).map_err(|err| CoreError::VulkanError(err))?;

        let frames = FrameInFlightManager::create(
            vulkan_context.swap_chain().swap_chain_image_count() as _,
            |_| {
                Ok(
                    RenderFrame {
                        command_buffer: command_buffers.remove(0),
                        fence: ManagedFence::signaled(vulkan_context.clone()).map_err(|err| CoreError::VulkanError(err))?,
                        semaphore_acquired: ManagedSemaphore::new(vulkan_context.clone(), &ManagedSemaphoreDescription{}).map_err(|err| CoreError::VulkanError(err))?,
                        semaphore_rendered: ManagedSemaphore::new(vulkan_context.clone(), &ManagedSemaphoreDescription{}).map_err(|err| CoreError::VulkanError(err))?
                    }
                )
            }
        )?;

        self.frames.init(frames);

        Ok(())

    }

    fn destroy(&mut self, _vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {

        if let Some(frames) = self.frames.take() {
            for frame in &frames {
                frame.fence.destroy();
                frame.semaphore_acquired.destroy();
                frame.semaphore_rendered.destroy();
            }
        }

        if let Some(pool) = self.command_pool.take() {
            pool.destroy();
        }

        if let Some(p) = self.pipeline.take() {
            p.destroy();
        }

        if let Some(p) = self.pipeline_layout.take() {
            p.destroy();
        }

        Ok(())

    }

    fn resize(&mut self, vulkan_context: Arc<VulkanContext>, new_extent: &VkExtent2D) -> Result<(), CoreError> {
        Ok(())
    }

    fn render(&mut self, vulkan_context: Arc<VulkanContext>, vk_renderer: &mut VulkanRenderer, _asset_service: &AssetService, _frame_context: &mut FrameContext) -> Result<(), CoreError> {

        let frame = self.frames.get_mut().current_mut();
        let pipeline = self.pipeline.get();
        let swap_chain = vulkan_context.swap_chain();

        frame.fence.wait_for(true, u64::MAX);
        frame.fence.reset();

        let image_index = vk_renderer.acquire(&frame.semaphore_acquired);
        let extent2d = swap_chain.extent2d();
        let swap_chain_image = swap_chain.image(image_index as _);

        let rendering_attachment = VkRenderingAttachmentInfo {
            image_view: swap_chain_image.image_view().handle(),
            image_layout: VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            load_op: VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_CLEAR,
            store_op: VkAttachmentStoreOp::VK_ATTACHMENT_STORE_OP_STORE,
            ..Default::default()
        };

        frame.command_buffer.reset().map_err(CoreError::VulkanError)?;
        frame.command_buffer.begin().map_err(CoreError::VulkanError)?;
        frame.command_buffer.transition_image_layout(swap_chain_image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        frame.command_buffer.begin_rendering(extent2d, None, &[rendering_attachment]);

        frame.command_buffer.bind_graphic_pipeline(&pipeline);
        frame.command_buffer.set_viewport_and_scissor(extent2d);
        frame.command_buffer.draw(3, 1, 0, 0);

        frame.command_buffer.end_rendering();
        frame.command_buffer.transition_image_layout(swap_chain_image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        frame.command_buffer.end().map_err(CoreError::VulkanError)?;

        vk_renderer.present(&[&frame.command_buffer], &frame.fence, &[&frame.semaphore_acquired], &[&frame.semaphore_rendered], image_index);

        self.frames.get_mut().next_frame();

        Ok(())

    }

}
