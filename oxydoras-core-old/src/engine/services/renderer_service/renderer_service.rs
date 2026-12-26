use std::sync::Arc;
use oxydoras_vulkan::binding::make_api_version;
use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::engine::vulkan_context::{VulkanContext, VulkanContextDescription};
use oxydoras_vulkan::engine::vulkan_renderer::{VulkanRenderer, VulkanRendererDescription};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::wrappers::instance::Instance;
use oxydoras_vulkan::wrappers::surface::Surface;
use crate::common::error::CoreError;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::engine::services::renderer_service::renderer_trait::RendererTrait;
use crate::engine::services::stat_service::stat_service::StatsService;
use crate::frame::frame_context::FrameContext;

pub const VULKAN_LIB_NAME: &str = "vulkan-1.dll";

pub struct RendererDescription {
    pub width: u32,
    pub height: u32,
    pub enable_debugging: bool,
    pub enable_vsync: bool,
    pub frames_in_flight: u32,
}

pub struct RendererService {
    pub context: Arc<VulkanContext>,
    pub vk_renderer: VulkanRenderer,
    pub renderer: Box<dyn RendererTrait>,
    _stats_service: Arc<StatsService>,
}

impl RendererService {

    pub fn new<F>(description: &RendererDescription, surface_factory: F, renderer: Box<dyn RendererTrait>, stats_service: Arc<StatsService>) -> Result<RendererService, CoreError>
    where
        F: FnOnce(&Instance) -> Result<Surface, VkError>, {

        let vk_lib = VkLibrary::new(VULKAN_LIB_NAME).expect("failed to load vulkan library");

        let vulkan_context =
            Arc::new(
                VulkanContext::new(
                    VkVulkan::new(&vk_lib),
                    surface_factory,
                    &VulkanContextDescription {
                        app_name: c"MyApp".as_ptr(),
                        app_version: make_api_version(0, 1, 0, 0),
                        window_width: description.width,
                        window_height: description.height,
                        frame_count: description.frames_in_flight,
                        enable_debugger: description.enable_debugging,
                        enable_vsync: description.enable_vsync,
                    }
                ).map_err(|err| CoreError::VulkanError(err))?
            );

        let vk_renderer = VulkanRenderer::new(vulkan_context.clone(), &VulkanRendererDescription{}).map_err(|err| CoreError::VulkanError(err))?;

        Ok(RendererService {
            context: vulkan_context,
            vk_renderer,
            renderer,
            _stats_service: stats_service
        })

    }

    pub fn setup(&mut self, asset_service: &mut AssetService) -> Result<(), CoreError> {
        self.renderer.setup(self.context.clone(), asset_service)
    }

    pub fn destroy(&mut self) -> Result<(), CoreError> {

        self.vk_renderer.wait_idle();
        self.renderer.destroy(self.context.clone())?;
        self.context.destroy();

        Ok(())

    }

}

impl RendererService {

    pub(crate) fn render(&mut self, asset_service: &AssetService, frame_context: &mut FrameContext) -> Result<(), CoreError> {

        let recreate_swapchain = {
            let _timer = self._stats_service.scoped_timer("RendererService::pre-render");
            self.vk_renderer.pre_render()?
        };

        if recreate_swapchain {
            let _timer = self._stats_service.scoped_timer("RendererService::resize");
            self.renderer.resize(self.context.clone(), self.context.swap_chain().extent2d())?;
        }

        self.renderer.render(self.context.clone(), &mut self.vk_renderer, asset_service, frame_context, self._stats_service.clone())?;
        {
            let _timer = self._stats_service.scoped_timer("RendererService::post-render");
            self.vk_renderer.post_render()?;
        }

        Ok(())

    }

}