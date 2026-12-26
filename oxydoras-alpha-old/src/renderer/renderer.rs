use std::sync::Arc;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::renderer_service::frame_in_flight_manager::FrameInFlightManager;
use oxydoras_core::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use oxydoras_core::engine::services::renderer_service::render_graph::graph::{CompiledRenderGraph, RenderGraphBuilder};
use oxydoras_core::engine::services::renderer_service::render_graph::pass::{Pass, PassContext, PassResource};
use oxydoras_core::engine::services::renderer_service::render_graph::render_graph_registry::{RenderGraphRegistry, TransientDescription};
use oxydoras_core::engine::services::renderer_service::render_graph::resource_id::{ResourceId, PASS_RESOURCE_DEPTH, PASS_RESOURCE_SWAPCHAIN};
use oxydoras_core::engine::services::renderer_service::render_pass::imgui::toolbar_gamestate_builder::ToolbarGamestateBuilder;
use oxydoras_core::engine::services::renderer_service::render_pass::imgui::toolbar_renderer_builder::ToolbarRendererBuilder;
use oxydoras_core::engine::services::renderer_service::render_pass::imgui_pass::ImguiPass;
use oxydoras_core::engine::services::renderer_service::renderer_resource::RendererResource;
use oxydoras_core::engine::services::renderer_service::renderer_trait::RendererTrait;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform::Uniform;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkFormat};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use oxydoras_vulkan::engine::command::managed_command_pool::{ManagedCommandPool, ManagedCommandPoolDescription};
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::ManagedDescriptorPool;
use oxydoras_vulkan::engine::sync::managed_semaphore::{ManagedSemaphore, ManagedSemaphoreDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;
use crate::renderer::renderer_frame::RendererFrame;
use crate::renderer::uniform::joint_uniform::JointUniform;
use crate::renderer::uniform::draw_uniform::DrawUniform;
use crate::renderer::uniform::light_uniform::LightUniform;
use crate::renderer::pass::geometry_pass::GeometryPass;
use crate::renderer::uniform::world_uniform::WorldUniform;


const GPU_RESOURCE_MANAGER_BUDGET: usize = 5;
pub const PASS_RESOURCE_ALBEDO: PassResource = PassResource { id: ResourceId("alpha_albedo"), format: VkFormat::VK_FORMAT_R16G16B16A16_UNORM, is_depth: false };

pub struct Renderer {

    //Core rendering
    command_pool: RendererResource<ManagedCommandPool>,
    semaphores_rendered: Vec<ManagedSemaphore>,

    //Gpu Resource Manager
    gpu_resource_manager: RendererResource<GpuResourceManager>,

    //Render Graph
    render_graph_registry: RendererResource<RenderGraphRegistry>,
    compiled_render_graph: Option<CompiledRenderGraph>,

    //World data
    world_data_descriptor_pool: RendererResource<ManagedDescriptorPool>,
    light_data_descriptor_pool: RendererResource<ManagedDescriptorPool>,
    joint_data_descriptor_pool: RendererResource<ManagedDescriptorPool>,
    draw_data_descriptor_pool: RendererResource<ManagedDescriptorPool>,

    //Framed data
    frames: RendererResource<FrameInFlightManager<RendererFrame>>,

}

impl Renderer {

    pub fn new() -> Self {
        Renderer {
            frames: RendererResource::new(),
            command_pool:  RendererResource::new(),
            semaphores_rendered: Vec::new(),
            gpu_resource_manager: RendererResource::new(),
            render_graph_registry: RendererResource::new(),
            compiled_render_graph: None,
            world_data_descriptor_pool: RendererResource::new(),
            light_data_descriptor_pool: RendererResource::new(),
            joint_data_descriptor_pool: RendererResource::new(),
            draw_data_descriptor_pool: RendererResource::new(),
        }
    }

}

impl RendererTrait for Renderer {

    fn setup(&mut self, vulkan_context: Arc<VulkanContext>, asset_service: &mut AssetService) -> Result<(), CoreError> {

        self.command_pool.init(create_command_pool(vulkan_context.clone())?);

        for _ in 0..vulkan_context.swap_chain().swap_chain_image_count() {
            self.semaphores_rendered.push(create_semaphore(vulkan_context.clone())?);
        }

        self.gpu_resource_manager.init(GpuResourceManager::new(vulkan_context.clone())?);

        self.world_data_descriptor_pool.init(create_world_data_descriptor_pool(vulkan_context.clone())?);
        self.light_data_descriptor_pool.init(create_light_data_descriptor_pool(vulkan_context.clone())?);
        self.joint_data_descriptor_pool.init(JointUniform::create_descriptor_pool(vulkan_context.clone(), vulkan_context.frames_in_flight())?);
        self.draw_data_descriptor_pool.init(DrawUniform::create_descriptor_pool(vulkan_context.clone(), vulkan_context.frames_in_flight())?);

        self.frames.init(create_frames(
            vulkan_context.clone(),
            self.command_pool.get(),
            self.world_data_descriptor_pool.get(),
            self.light_data_descriptor_pool.get(),
            self.joint_data_descriptor_pool.get(),
            self.draw_data_descriptor_pool.get()
        )?);


        let provided_descriptor_layout = {
            let frame = self.frames.get().current();
            &[
                self.gpu_resource_manager.get().layout().handle(),
                frame.get_world_data_layout().handle(),
                frame.get_light_data_layout().handle(),
                frame.get_joint_data_layout().handle(),
                frame.get_draw_data_layout().handle(),
            ]
        };

        self.render_graph_registry.init(create_render_graph_registry(vulkan_context.clone())?);
        self.compiled_render_graph = Some(compile_render_graph(
            vulkan_context.clone(),
            asset_service,
            self.gpu_resource_manager.get_mut(),
            self.render_graph_registry.get(),
            provided_descriptor_layout)?
        );

        Ok(())

    }

    fn destroy(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {

        if let Some(mut frames) = self.frames.take() {
            for frame in &mut frames {
                frame.destroy();
            }
        }

        if let Some(pool) = self.command_pool.take() {
            pool.destroy();
        }

        for semaphore in &self.semaphores_rendered {
            semaphore.destroy();
        }

        if let Some(gpu_resource_manager) = self.gpu_resource_manager.take() {
            gpu_resource_manager.destroy();
        }

        if let Some(mut render_graph_registry) = self.render_graph_registry.take() {
            render_graph_registry.destroy_all(vulkan_context.clone());
        }

        if let Some(mut graph) = self.compiled_render_graph.take() {
            graph.destroy_all(vulkan_context.clone());
        }

        if let Some(world_data_descriptor_pool) = self.world_data_descriptor_pool.take() {
            world_data_descriptor_pool.destroy();
        }

        if let Some(light_data_descriptor_pool) = self.light_data_descriptor_pool.take() {
            light_data_descriptor_pool.destroy();
        }

        if let Some(joint_data_descriptor_pool) = self.joint_data_descriptor_pool.take() {
            joint_data_descriptor_pool.destroy();
        }

        if let Some(draw_data_descriptor_pool) = self.draw_data_descriptor_pool.take() {
            draw_data_descriptor_pool.destroy();
        }

        Ok(())
    }

    fn resize(&mut self, vulkan_context: Arc<VulkanContext>, new_extent: &VkExtent2D) -> Result<(), CoreError> {

        self.render_graph_registry.get_mut().recreate_all(vulkan_context.clone());

        if let Some(render_graph) = self.compiled_render_graph.as_mut() {
            render_graph.resize_all(vulkan_context, self.render_graph_registry.get(), new_extent)?;
        }

        Ok(())

    }

    fn render(&mut self, vulkan_context: Arc<VulkanContext>, vk_renderer: &mut VulkanRenderer, asset_service: &AssetService, frame_context: &mut FrameContext, stats_service: Arc<StatsService>) -> Result<(), CoreError> {

        //Extract from RenderResource
        let frames = self.frames.get_mut();

        //Usefull vars
        let current_frame_index = frames.current_frame();
        let current_frame = frames.current_mut();
        {
            let _timer = stats_service.scoped_timer("AlphaRenderer::wait-for-frame-fence");
            current_frame.fence.wait_for(true, u64::MAX);
        }

        let image_index = {
            let _timer = stats_service.scoped_timer("AlphaRenderer::acquire-swapchain-image");
            let image_index = vk_renderer.acquire(&current_frame.semaphore_acquired);
            if vk_renderer.needs_swapchain_recreation() {
                return Ok(());
            }
            image_index
        };

        let render_graph_registry = self.render_graph_registry.get();

        //Upload resource to gpu
        {
            let _timer = stats_service.scoped_timer("AlphaRenderer::upload-resources");
            let gpu_resource_manager = self.gpu_resource_manager.get_mut();
            gpu_resource_manager.process_upload_queue(asset_service, GPU_RESOURCE_MANAGER_BUDGET)?;
        }

        //Update world data from scene
        {
            let _timer = stats_service.scoped_timer("AlphaRenderer::update-uniforms");
            if let Some(scene_view) = frame_context.scene_views.first() {
                let world_data = current_frame.get_world_data_mut();
                world_data.expect("WorldDataUniform manquant dans les ressources de la frame").update(&scene_view.world_data)?;
                let light_data = current_frame.get_light_data_mut();
                light_data.expect("LightDataUniform manquant dans les ressources de la frame").update(&scene_view)?;
                let joint_data = current_frame.get_joint_data_mut();
                joint_data.expect("JointUniform manquant dans les ressources de la frame").update(&scene_view, asset_service)?;
            }
        }

        //Create Pass Context
        let mut pass_context = PassContext {
            vk_context: vulkan_context,
            render_graph_registry: &render_graph_registry,
            command_buffer: &current_frame.command_buffer,
            gpu_resource_manager: self.gpu_resource_manager.get_mut(),
            asset_service,
            stats_service: stats_service.clone(),
            frame_context,
            frame_index: current_frame_index,
            image_index: image_index as usize,
            renderer_resource: &mut current_frame.resources,
        };

        {
            let _timer = stats_service.scoped_timer("AlphaRenderer::record-commands");
            let command_buffer = &current_frame.command_buffer;
            command_buffer.reset().map_err(CoreError::VulkanError)?;
            command_buffer.begin().map_err(CoreError::VulkanError)?;

            {
                let _timer = stats_service.scoped_timer("AlphaRenderer::execute-render-graph");
                if let Some(graph) = &mut self.compiled_render_graph {
                    graph.execute(&self.render_graph_registry.get(), &mut pass_context)?;
                }
            }

            let command_buffer = &current_frame.command_buffer;
            command_buffer.end().map_err(CoreError::VulkanError)?;
        }

        {
            let _timer = stats_service.scoped_timer("AlphaRenderer::submit-and-present");
            let current_frame = frames.current_mut();
            current_frame.fence.reset();
            Self::present(vk_renderer, current_frame, &self.semaphores_rendered[image_index as usize], image_index);

            frames.next_frame();
        }

        Ok(())
    }

}

impl Renderer {

    fn present(vk_renderer: &mut VulkanRenderer, frame: &mut RendererFrame, semaphore_rendered: &ManagedSemaphore, image_index: u32) {
        vk_renderer.present(&[&frame.command_buffer], &frame.fence, &[&frame.semaphore_acquired], &[&semaphore_rendered], image_index);
    }

}

fn create_world_data_descriptor_pool(vulkan_context: Arc<VulkanContext>) -> Result<ManagedDescriptorPool, CoreError> {
    WorldUniform::create_descriptor_pool(vulkan_context.clone(), vulkan_context.frames_in_flight())
}

fn create_light_data_descriptor_pool(vulkan_context: Arc<VulkanContext>) -> Result<ManagedDescriptorPool, CoreError> {
    LightUniform::create_descriptor_pool(vulkan_context.clone(), vulkan_context.frames_in_flight())
}

fn compile_render_graph(
    vulkan_context: Arc<VulkanContext>,
    asset_service: &mut AssetService,
    gpu_resource_manager: &mut GpuResourceManager,
    render_pass_registry: &RenderGraphRegistry,
    provided_layout: &[VkNonDispatchableHandle]
) -> Result<CompiledRenderGraph, CoreError> {

    let mut imgui_pass = Box::new(ImguiPass::new(vulkan_context.clone(), render_pass_registry, asset_service, gpu_resource_manager, PASS_RESOURCE_ALBEDO, PASS_RESOURCE_SWAPCHAIN)?);
    imgui_pass.set_gpu_resource_gui_builder(ToolbarRendererBuilder::build());
    imgui_pass.set_gamestate_gui_builder(ToolbarGamestateBuilder::build());

    let passes: Vec<Box<dyn Pass>> = vec![
       // Box::new(LoadScenePass::new(PASS_RESOURCE_ALBEDO, [0.02, 0.02, 0.02, 1.0])),
        Box::new(GeometryPass::new(vulkan_context.clone(), PASS_RESOURCE_ALBEDO, PASS_RESOURCE_DEPTH, provided_layout)?),
        imgui_pass
    ];

    let mut builder = RenderGraphBuilder::new();

    for pass in passes {
        builder.add_pass(pass);
    }

    Ok(builder.compile())

}

fn create_render_graph_registry(vulkan_context: Arc<VulkanContext>) -> Result<RenderGraphRegistry, CoreError> {
    let mut registry = RenderGraphRegistry::new(vulkan_context.swap_chain().swap_chain_image_count() as _);
    registry.declare_transient(vulkan_context.clone(), PASS_RESOURCE_ALBEDO, TransientDescription::from_pass_resource(PASS_RESOURCE_ALBEDO));
    registry.declare_transient(vulkan_context.clone(), PASS_RESOURCE_DEPTH, TransientDescription::from_pass_resource(PASS_RESOURCE_DEPTH));
    Ok(registry)
}

fn create_semaphore(vulkan_context: Arc<VulkanContext>) -> Result<ManagedSemaphore, CoreError> {
    ManagedSemaphore::new(vulkan_context.clone(), &ManagedSemaphoreDescription {}).map_err(|err| CoreError::VulkanError(err))
}

fn create_command_pool(vulkan_context: Arc<VulkanContext>) -> Result<ManagedCommandPool, CoreError> {
    ManagedCommandPool::new(
        vulkan_context.clone(),
        ManagedCommandPoolDescription::new(vulkan_context.physical_device_selection().queue_indices.graphics_family)
    ).map_err(|err| CoreError::VulkanError(err))
}

fn create_frames(vulkan_context: Arc<VulkanContext>, command_pool: &ManagedCommandPool, world_data_descriptor_pool: &ManagedDescriptorPool, light_data_descriptor_pool: &ManagedDescriptorPool, joint_data_descriptor_pool: &ManagedDescriptorPool, draw_data_descriptor_pool: &ManagedDescriptorPool) -> Result<FrameInFlightManager<RendererFrame>, CoreError> {

    let mut command_buffers = command_pool.allocate_command_buffers(
        VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY,
        vulkan_context.swap_chain().swap_chain_image_count(),
    ).map_err(|err| CoreError::VulkanError(err))?;

    FrameInFlightManager::create(
        vulkan_context.frames_in_flight() as _,
        |_| RendererFrame::new(
            vulkan_context.clone(),
            command_buffers.remove(0),
            WorldUniform::new(vulkan_context.clone(), world_data_descriptor_pool)?,
            LightUniform::new(vulkan_context.clone(), light_data_descriptor_pool)?,
            JointUniform::new(vulkan_context.clone(), joint_data_descriptor_pool)?,
            DrawUniform::new(vulkan_context.clone(), draw_data_descriptor_pool)?,
        )
    )

}
