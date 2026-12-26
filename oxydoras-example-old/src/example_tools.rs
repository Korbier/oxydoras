use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::engine::services::window_service::{WindowDescription, WindowService};
use oxydoras_vulkan::binding::make_api_version;
use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::engine::vulkan_context::{VulkanContext, VulkanContextDescription};
use oxydoras_vulkan::errors::vk_error::VkError;

pub const DEFAULT_WIDTH: u32 = 800;
pub const DEFAULT_HEIGHT: u32 = 800;

pub const DEFAULT_FRAME_COUNT: u32 = 3;

pub struct ExampleTools;

impl ExampleTools {

    pub fn create_window() -> Result<WindowService, CoreError> {
        WindowService::new(
            &WindowDescription {
                window_resizable: true,
                window_maximized: false,
                window_width: DEFAULT_WIDTH,
                window_height: DEFAULT_HEIGHT,
                window_title: "Example".to_string()
            },
            StatsService::new()
        )
    }

    pub fn create_context(vk_library: &VkLibrary, window: &WindowService) -> Result<VulkanContext, CoreError> {
        VulkanContext::new(
            VkVulkan::new(vk_library),
            |instance| window.create_vk_surface(&instance).map_err(|_| VkError::SurfaceCreationError),
            &VulkanContextDescription {
                app_name: c"MyApp".as_ptr(),
                app_version: make_api_version(0, 1, 0, 0),
                window_width: DEFAULT_WIDTH,
                window_height: DEFAULT_HEIGHT,
                frame_count: DEFAULT_FRAME_COUNT,
                enable_debugger: true,
                enable_vsync: true,
            }
        ).map_err(|err| CoreError::VulkanError(err))
    }

}