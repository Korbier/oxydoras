//! Exemple : créer un swapchain avec les wrappers, le recréer pour changer de taille, et le laisser détruire tout ce dont il dépend.
//!
//! `007_swapchain.rs` fait la même chose avec le binding seul, puis présente une image. Comme lui, ce test est ignoré
//! si le pilote ne propose pas `VK_EXT_headless_surface`.

mod common;

use std::ffi::{CStr, c_void};
use std::sync::{Arc, Mutex};

use common::{EXT_HEADLESS_SURFACE_NAME, load_vulkan, create_headless_surface, extension_available};
use oxydoras_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::wrappers::{RawDebugger, RawDebuggerDescription, RawInstance, RawInstanceDescription, RawSurface, RawSwapChain, RawSwapChainDescription};

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(severity: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    let faults = VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
    if faults.contains(severity) {
        // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
        let message = unsafe { CStr::from_ptr((*data).p_message) };
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(message.to_string_lossy().into_owned());
        }
    }
    VkBool32::VK_FALSE
}

#[test]
fn the_swapchain_keeps_its_parents_alive() -> Result<(), VkError> {
    let vulkan = load_vulkan();
    if !extension_available(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
        return Ok(());
    }

    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME), VkName::new(KHR_SURFACE_NAME), VkName::new(EXT_HEADLESS_SURFACE_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"test du swapchain",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
        debugger: None,
    };
    let instance = Arc::new(RawInstance::new(&vulkan, &description)?);
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = RawDebugger::new(&instance, &unsafe { RawDebuggerDescription::new(receive) })?;

    // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
    let surface = Arc::new(unsafe { RawSurface::from_handle(&instance, create_headless_surface(instance.vulkan(), &instance.handle())) }?);

    // Ce que la surface accepte, avec ce GPU.
    let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
    let handle = physical_device.raw_physical_device().handle();
    let family = physical_device.raw_physical_device().queue_families().iter().position(|family| family.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
    let khr_surface = instance.vulkan().khr_surface()?;
    let mut presentable = VkBool32::VK_FALSE;
    unsafe { khr_surface.vk_get_physical_device_surface_support_khr(&handle, family, surface.handle(), &mut presentable) }.into_result()?;
    assert!(presentable.as_bool());
    let mut capabilities = VkSurfaceCapabilitiesKHR::default();
    unsafe { khr_surface.vk_get_physical_device_surface_capabilities_khr(&handle, surface.handle(), &mut capabilities) }.into_result()?;
    let formats = unsafe { khr_surface.vk_get_physical_device_surface_formats_khr(&handle, surface.handle()) }?;

    let extensions = [VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)];
    let description = DeviceDescription {
        graphic_queue_family: family,
        transfer_queue_family: family,
        compute_queue_family: family,
        present_queue_family: family,
        extensions: &extensions,
        ..Default::default()
    };
    let device = Device::new(physical_device, &description)?;

    let description = RawSwapChainDescription {
        surface_format: formats[0],
        present_mode: VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR, // garanti partout
        image_extent: VkExtent2D::new(64, 64),
        min_image_count: capabilities.min_image_count,
        pre_transform: capabilities.current_transform,
        composite_alpha: VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR,
        old_swapchain: None,
        queue_families: &[family],
    };
    assert!(capabilities.supported_composite_alpha.contains(description.composite_alpha));
    let old = RawSwapChain::new(device.raw(), &surface, &description)?;

    // La fenêtre change de taille : le nouveau swapchain remplace l'ancien, que l'on détruit quand le GPU a fini.
    let description = RawSwapChainDescription { image_extent: VkExtent2D::new(128, 128), old_swapchain: Some(&old), ..description };
    let swap_chain = RawSwapChain::new(device.raw(), &surface, &description)?;
    // Un swapchain ne se remplace qu'une fois.
    assert!(matches!(RawSwapChain::new(device.raw(), &surface, &description), Err(VkError::SwapChainAlreadyReplaced)));
    device.raw().wait_idle()?;
    drop(old);
    assert!(swap_chain.image_count() >= capabilities.min_image_count);
    assert!(swap_chain.images().iter().all(|image| !image.is_null()));

    // Dans le mauvais ordre exprès : le swapchain garde le device et la surface, qui gardent l'instance.
    drop(instance);
    drop(surface);
    drop(device);
    drop(swap_chain);

    // Le dernier à garder l'instance : il reçoit les messages de toutes les autres destructions.
    drop(debugger);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}
