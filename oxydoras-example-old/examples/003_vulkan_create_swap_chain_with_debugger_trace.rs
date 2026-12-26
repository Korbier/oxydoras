use tracing::Level;
use tracing_subscriber::{filter, fmt};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::engine::services::window_service::{WindowDescription, WindowService};
use oxydoras_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME, KHR_WIN32_SURFACE_NAME};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_4;
use oxydoras_vulkan::binding::make_api_version;
use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use oxydoras_vulkan::engine::debugger::debugger_callbacks::DebuggerCallbacks;
use oxydoras_vulkan::engine::device_selection::physical_device_selector::PhysicalDeviceSelector;
use oxydoras_vulkan::engine::swapchain::managed_swap_chain::{ManagedSwapChain, ManagedSwapChainDescription};
use oxydoras_vulkan::wrappers::debugger::{Debugger, DebuggerDescription};
use oxydoras_vulkan::wrappers::device::{Device, DeviceDescription};
use oxydoras_vulkan::wrappers::instance::{Instance, InstanceDescription};

pub const VULKAN_LIB_NAME: &str = "vulkan-1.dll";

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    let (non_blocking, _guard) = tracing_appender::non_blocking(std::io::stdout());
    tracing_subscriber::registry()
        .with(fmt::Layer::default().with_writer(non_blocking))
        .with(filter::Targets::new().with_target("oxydoras_vulkan::engine::debugger", Level::TRACE))
        .init();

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
    let vk_vulkan: VkVulkan = VkVulkan::new(&vk_lib);

    let instance = Instance::new(
        &vk_vulkan,
        &InstanceDescription {
            enabled_extension: vec![
                KHR_SURFACE_NAME.as_ptr(),
                KHR_WIN32_SURFACE_NAME.as_ptr(),
                EXT_DEBUG_UTILS_NAME.as_ptr(),
            ],
            enabled_layers: vec![
                LAYER_KHRONOS_VALIDATION_NAME.as_ptr(),
            ],
            application_name: c"MyApp".as_ptr(),
            application_version: make_api_version(0, 1, 0, 0),
            engine_name:  c"MyEngine".as_ptr(),
            engine_version: make_api_version(0, 1, 0, 0),
            api_version: VK_VERSION_1_4
        },
    ).map_err(|err| CoreError::VulkanError(err))?;

    let debugger = Debugger::new(&vk_vulkan, &instance, DebuggerDescription {
        callback: DebuggerCallbacks::TRACING
    }).map_err(|err| CoreError::VulkanError(err))?;

    let surface = window.create_vk_surface(&instance)?;
    let physical_device_selection = PhysicalDeviceSelector::select(&vk_vulkan, &instance, &surface,).map_err(|err| CoreError::VulkanError(err))?;

    let device = Device::new(
        &vk_vulkan,
        &physical_device_selection.physical_device,
        &DeviceDescription {
            enabled_extensions: &[
                KHR_SWAPCHAIN_EXTENSION_NAME.as_ptr()
            ],
            enabled_features: &VkPhysicalDeviceFeatures::default(),
            graphic_queue_indice: physical_device_selection.queue_indices.graphics_family,
            transfer_queue_indice: physical_device_selection.queue_indices.transfer_family,
            compute_queue_indice: physical_device_selection.queue_indices.compute_family,
            present_queue_indice: physical_device_selection.queue_indices.present_family,
        },
    ).map_err(|err| CoreError::VulkanError(err))?;

    let swap_chain = ManagedSwapChain::new(
        &vk_vulkan,
        &instance,
        &physical_device_selection,
        &device,
        &surface,
        &ManagedSwapChainDescription {
            width,
            height,
            vsync: false,
            frame_count: 3,
            queue_indices: physical_device_selection.queue_indices
        }
    ).map_err(|err| CoreError::VulkanError(err))?;

    println!("{}", instance);
    println!("{}", debugger);
    println!("{}", surface);
    println!("{}", physical_device_selection.physical_device);
    println!("{}", device);
    println!("{}", swap_chain.swap_chain());

    while !window.should_close() {
        window.poll_events();
    }

    swap_chain.destroy(&vk_vulkan, &instance, &device,);
    device.destroy(&vk_vulkan);
    surface.destroy(&vk_vulkan, &instance,);
    debugger.destroy(&vk_vulkan, &instance);
    instance.destroy(&vk_vulkan);

    Ok(())

}