use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::engine::services::window_service::{WindowDescription, WindowService};
use oxydoras_vulkan::binding::make_api_version;
use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::engine::vulkan_context::{VulkanContext, VulkanContextDescription};
use oxydoras_vulkan::errors::vk_error::VkError;

pub const VULKAN_LIB_NAME: &str = "vulkan-1.dll";

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    let width = 800;
    let height = 600;

    let window = WindowService::new(
        &WindowDescription {
            window_resizable: true,
            window_maximized: false,
            window_width: width,
            window_height: height,
            window_title: "Create SwapChain".to_string()
        },
        StatsService::new()
    )?;

    let vk_lib = VkLibrary::new(VULKAN_LIB_NAME).expect("failed to load vulkan library");

    let vk_context = VulkanContext::new(
        VkVulkan::new(&vk_lib),
        |instance| window.create_vk_surface(&instance).map_err(|_| VkError::SurfaceCreationError),
        &VulkanContextDescription {
            app_name: c"MyApp".as_ptr(),
            app_version: make_api_version(0, 1, 0, 0),
            window_width: width,
            window_height: height,
            frame_count: 3,
            enable_debugger: true,
            enable_vsync: true,
        }
    ).map_err(|err| CoreError::VulkanError(err))?;

    println!("{}", vk_context);

    while !window.should_close() {
        window.poll_events();
    }

    vk_context.destroy();

    Ok(())

}