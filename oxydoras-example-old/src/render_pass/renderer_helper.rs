use std::sync::Arc;
use tracing::error;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::command::managed_command_pool::{ManagedCommandPool, ManagedCommandPoolDescription};
use oxydoras_vulkan::engine::sync::managed_fence::ManagedFence;
use oxydoras_vulkan::engine::sync::managed_semaphore::{ManagedSemaphore, ManagedSemaphoreDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::common::resources::Resources;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::renderer_service::frame_in_flight_manager::FrameInFlightManager;
use oxydoras_core::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use oxydoras_core::engine::services::renderer_service::render_graph::graph::{CompiledRenderGraph, RenderGraphBuilder};
use oxydoras_core::engine::services::renderer_service::render_graph::pass::{Pass, PassContext, PassResource};
use oxydoras_core::engine::services::renderer_service::render_graph::render_graph_registry::{RenderGraphRegistry, TransientDescription};
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::frame::frame_context::FrameContext;

pub struct RendererHelperDescription {
    pub pass_resources: Vec<PassResource>
}

#[derive(Debug)]
struct RendererHelperFrame {
    command_buffer: ManagedCommandBuffer,
    fence: ManagedFence,
    semaphore_acquired: ManagedSemaphore
}

pub struct RendererHelper {

    frames: FrameInFlightManager<RendererHelperFrame>,
    command_pool: ManagedCommandPool,
    semaphores_rendered: Vec<ManagedSemaphore>,
    render_graph_registry: RenderGraphRegistry,
    compiled_render_graph: Option<CompiledRenderGraph>,
    gpu_resource_manager: GpuResourceManager,

}

impl RendererHelper {

    pub fn new(vulkan_context: Arc<VulkanContext>, description: RendererHelperDescription) -> Self {

        let command_pool = RendererHelper::create_command_pool(vulkan_context.clone());
        let frames = RendererHelper::create_frames_in_flight_manager(vulkan_context.clone(), &command_pool);
        let semaphores_rendered = RendererHelper::create_semaphores_rendered(vulkan_context.clone());
        let render_graph_registry = RendererHelper::create_render_graph_registry(vulkan_context.clone(), &description);
        let gpu_resource_manager = RendererHelper::create_gpu_resource_manager(vulkan_context.clone());

        RendererHelper {
            command_pool,
            frames,
            semaphores_rendered,
            render_graph_registry,
            compiled_render_graph: None,
            gpu_resource_manager,
        }

    }

    pub fn compile_render_graph(&mut self, passes: Vec<Box<dyn Pass>>) {

        let mut builder = RenderGraphBuilder::new();

        for pass in passes {
            builder.add_pass(pass);
        }

        self.compiled_render_graph = Some(builder.compile());

    }

    pub fn destroy(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {

        for frame in &self.frames {
            frame.fence.destroy();
            frame.semaphore_acquired.destroy()
        }

        self.command_pool.destroy();

        for semaphore in &self.semaphores_rendered {
            semaphore.destroy();
        }

        if let Some(mut graph) = self.compiled_render_graph.take() {
            graph.destroy_all(vulkan_context.clone());
        }

        self.render_graph_registry.destroy_all(vulkan_context.clone());
        self.gpu_resource_manager.destroy();

        Ok(())
    }

    pub fn command_buffer(&self) -> &ManagedCommandBuffer {
        &self.frames.current().command_buffer
    }

    pub fn gpu_resource_manager(&self) -> &GpuResourceManager {
        &self.gpu_resource_manager
    }

    pub fn gpu_resource_manager_mut(&mut self) -> &mut GpuResourceManager {
        &mut self.gpu_resource_manager
    }

    pub fn render_graph_registry(&self) -> &RenderGraphRegistry {
        &self.render_graph_registry
    }

    pub fn render_graph_registry_mut(&mut self) -> &mut RenderGraphRegistry {
        &mut self.render_graph_registry
    }

    pub fn compiled_render_graph(&self) -> Option<&CompiledRenderGraph> {
        self.compiled_render_graph.as_ref()
    }

    pub fn compiled_render_graph_mut(&mut self) -> Option<&mut CompiledRenderGraph> {
        self.compiled_render_graph.as_mut()
    }

    pub fn current_frame(&self) -> usize {
        self.frames.current_frame()
    }

}

impl RendererHelper {

    pub fn render(&mut self, vulkan_context: Arc<VulkanContext>, image_index: u32, asset_service: &AssetService, renderer_resource: &Resources, frame_context: &mut FrameContext, stats_service: Arc<StatsService>) -> Result<(), CoreError> {

        let frame_in_flight_index = self.current_frame();
        self.gpu_resource_manager.process_upload_queue(asset_service, 5)?;

        {
            let command_buffer = self.command_buffer();
            command_buffer.reset().map_err(CoreError::VulkanError)?;
            command_buffer.begin().map_err(CoreError::VulkanError)?;
        }

        let render_graph_registry = &self.render_graph_registry;
        let command_buffer = &self.frames.current().command_buffer;
        let gpu_resource_manager = &mut self.gpu_resource_manager;
        let mut pass_context = PassContext {
            vk_context: vulkan_context,
            render_graph_registry,
            command_buffer,
            gpu_resource_manager,
            asset_service,
            stats_service,
            renderer_resource,
            frame_context,
            frame_index: frame_in_flight_index,
            image_index: image_index as usize,
        };

        if let Some(graph) = &mut self.compiled_render_graph {
            graph.execute(&self.render_graph_registry, &mut pass_context)?;
        }

        {
            let command_buffer = self.command_buffer();
            command_buffer.end().map_err(CoreError::VulkanError)?;
        }

        Ok(())

    }

    pub fn resize(&mut self, vulkan_context: Arc<VulkanContext>, new_extent: &VkExtent2D) {

        self.render_graph_registry.recreate_all(vulkan_context.clone());

        if let Some(render_graph) = self.compiled_render_graph.as_mut() {
            render_graph.resize_all(vulkan_context, &self.render_graph_registry, new_extent).expect("Error !!");
        }

    }

    pub fn wait_and_acquire<'a>(&mut self, vk_renderer: &mut VulkanRenderer) -> u32 {

        let frame = self.frames.current_mut();

        frame.fence.wait_for(true, u64::MAX);
        frame.fence.reset();

        vk_renderer.acquire(&frame.semaphore_acquired)

    }

    pub fn present_and_next(&mut self, vk_renderer: &mut VulkanRenderer, image_index: u32) -> Result<(), CoreError> {

        let frame = self.frames.current_mut();

        vk_renderer.present(&[&frame.command_buffer], &frame.fence, &[&frame.semaphore_acquired], &[&self.semaphores_rendered[image_index as usize]], image_index);
        self.frames.next_frame();

        Ok(())

    }

}

impl RendererHelper {

    fn create_command_pool(vulkan_context: Arc<VulkanContext>) -> ManagedCommandPool {
        ManagedCommandPool::new(
            vulkan_context.clone(),
            ManagedCommandPoolDescription::new(vulkan_context.physical_device_selection().queue_indices.graphics_family)
        ).expect("Failed to create command pool")
    }

    fn create_frames_in_flight_manager(vulkan_context: Arc<VulkanContext>, command_pool: &ManagedCommandPool) -> FrameInFlightManager<RendererHelperFrame> {

        let mut command_buffers = command_pool.allocate_command_buffers(
            VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY,
            vulkan_context.swap_chain().swap_chain_image_count(),
        ).expect("Failed to allocate command buffers");

        FrameInFlightManager::create(
            vulkan_context.frames_in_flight() as _,
            |_| {
                Ok(
                    RendererHelperFrame {
                        command_buffer: command_buffers.remove(0),
                        fence: ManagedFence::signaled(vulkan_context.clone()).map_err(|err| CoreError::VulkanError(err))?,
                        semaphore_acquired: ManagedSemaphore::new(vulkan_context.clone(), &ManagedSemaphoreDescription {}).map_err(|err| CoreError::VulkanError(err))?
                    }
                )
            }
        ).expect("Failed to create frame in flight manager")

    }

    fn create_semaphores_rendered(vulkan_context: Arc<VulkanContext>) -> Vec<ManagedSemaphore> {

        let mut semaphores = Vec::new();

        for _ in 0..vulkan_context.swap_chain().swap_chain_image_count() {
            if let Ok(semaphore) = ManagedSemaphore::new(vulkan_context.clone(), &ManagedSemaphoreDescription {}) {
                semaphores.push(semaphore);
            } else {
                error!("failed to create semaphore");
            }
        }

        semaphores

    }

    fn create_render_graph_registry(vulkan_context: Arc<VulkanContext>, description: &RendererHelperDescription) -> RenderGraphRegistry {

        let mut registry = RenderGraphRegistry::new(vulkan_context.swap_chain().swap_chain_image_count() as _);

        for pass_resource in &description.pass_resources {
            registry.declare_transient(vulkan_context.clone(), *pass_resource, TransientDescription::from_pass_resource(*pass_resource));
        }

        registry

    }

    fn create_gpu_resource_manager(vulkan_context: Arc<VulkanContext>) -> GpuResourceManager {
        GpuResourceManager::new(vulkan_context.clone()).expect("Failed to create gpu resource manager")
    }

}
