//! Exemple : créer un swapchain avec toolkit, qui choisit les réglages selon la surface, puis le recréer.
//!
//! `015_wrappers_swapchain.rs` fait ces choix lui-même, avec le wrapper `RawSwapChain`. Comme lui, le premier test est
//! ignoré si le pilote ne propose pas `VK_EXT_headless_surface`. Les autres vérifient les choix sans pilote.

mod common;

use std::ffi::{CStr, c_void};
use std::sync::Mutex;

use common::{EXT_HEADLESS_SURFACE_NAME, load_vulkan, create_headless_surface, extension_available};
use oxydoras_ext_vulkan::binding::constants::extensions::extension::{KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_types::{VkColorSpaceKHR, VkPresentModeKHR};
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_ext_vulkan::toolkit::context::device_selector::DeviceSelector;
use oxydoras_ext_vulkan::toolkit::context::instance::{DebuggerDescription, Instance, InstanceDescription};
use oxydoras_ext_vulkan::toolkit::context::surface::Surface;
use oxydoras_ext_vulkan::toolkit::swap_chain::swap_chain_selector::SwapChainSelector;
use oxydoras_ext_vulkan::toolkit::swap_chain::swap_chain_support_details::SwapChainSupportDetails;
use oxydoras_ext_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};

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
fn creates_and_recreates_a_swapchain() -> Result<(), VkError> {
    let vulkan = load_vulkan();
    if !extension_available(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
        return Ok(());
    }

    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = unsafe { DebuggerDescription::new(receive) };
    let instance_description = InstanceDescription {
        application_name: c"test du swapchain de toolkit",
        application_version: 1,
        extensions: &[VkName::new(KHR_SURFACE_NAME), VkName::new(EXT_HEADLESS_SURFACE_NAME)],
        debugger: Some(debugger),
    };
    let instance = Instance::new(&vulkan, &instance_description)?;

    // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
    let surface = unsafe { Surface::from_handle(&instance, create_headless_surface(instance.raw().vulkan(), &instance.raw().handle())) }?;

    let extensions = [VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)];
    // Tout ce que le moteur demande au GPU. Les familles de queues sont choisies par `select`.
    let requested = DeviceDescription { extensions: &extensions, use_bindless_descriptor: true, use_sampler_anisotropy: true, ..Default::default() };
    let (physical_device, description) = DeviceSelector::select(&instance, Some(&surface), &requested)?;
    let device = Device::new(physical_device, &description)?;

    let description = SwapChainDescription { width: 64, height: 64, vsync: true, old_swap_chain: None };
    let old = SwapChain::new(&device, &surface, &description)?;
    assert_eq!(old.raw().present_mode(), VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR);

    // Fenêtre réduite : pas de nouveau swapchain, et l'ancien reste valable.
    let minimized = SwapChain::new(&device, &surface, &SwapChainDescription { width: 0, height: 0, old_swap_chain: Some(&old), ..description });
    assert!(matches!(minimized, Err(VkError::SwapChainZeroExtent)));

    // Fenêtre rouverte, plus grande et sans vsync.
    let swap_chain = SwapChain::new(&device, &surface, &SwapChainDescription { width: 128, height: 96, vsync: false, old_swap_chain: Some(&old) })?;
    device.wait_idle()?;
    drop(old);
    assert_eq!((swap_chain.extent2d().width(), swap_chain.extent2d().height()), (128, 96));
    assert_eq!(swap_chain.images().len(), swap_chain.swap_chain_image_count() as usize);
    assert!(swap_chain.images().iter().all(|image| !image.handle().is_null() && !image.image_view_handle().is_null()));

    // Le swapchain garde en vie tout ce dont il dépend. `instance` part en dernier, pour que son debugger reçoive tous les messages.
    drop(surface);
    drop(device);
    drop(swap_chain);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

#[test]
fn selects_an_srgb_format_if_possible() {
    let format = |format| VkSurfaceFormatKHR { format, color_space: VkColorSpaceKHR::VK_COLOR_SPACE_SRGB_NONLINEAR_KHR };
    let choice = |formats| SwapChainSelector::select_surface_format(&SwapChainSupportDetails { formats, ..Default::default() }).map(|choice| choice.format);
    let (bgra, rgba, unorm) = (format(VkFormat::VK_FORMAT_B8G8R8A8_SRGB), format(VkFormat::VK_FORMAT_R8G8B8A8_SRGB), format(VkFormat::VK_FORMAT_B8G8R8A8_UNORM));

    // L'ordre de préférence est le nôtre, pas celui de la liste du pilote.
    assert!(matches!(choice(vec![unorm, rgba, bgra]), Ok(VkFormat::VK_FORMAT_B8G8R8A8_SRGB)));
    assert!(matches!(choice(vec![unorm, rgba]), Ok(VkFormat::VK_FORMAT_R8G8B8A8_SRGB)));
    assert!(matches!(choice(vec![unorm]), Ok(VkFormat::VK_FORMAT_B8G8R8A8_UNORM))); // le cas de lavapipe
    assert!(matches!(choice(vec![]), Err(VkError::SwapChainNoSuitableSurfaceFormat)));
}

#[test]
fn selects_the_present_mode() {
    let (fifo, relaxed) = (VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR, VkPresentModeKHR::VK_PRESENT_MODE_FIFO_RELAXED_KHR);
    let (mailbox, immediate) = (VkPresentModeKHR::VK_PRESENT_MODE_MAILBOX_KHR, VkPresentModeKHR::VK_PRESENT_MODE_IMMEDIATE_KHR);
    let choice = |present_modes, vsync| SwapChainSelector::select_present_mode(&SwapChainSupportDetails { present_modes, ..Default::default() }, vsync);

    assert_eq!(choice(vec![immediate, mailbox, fifo, relaxed], true), fifo);
    assert_eq!(choice(vec![immediate, mailbox, fifo], false), mailbox);
    assert_eq!(choice(vec![immediate, fifo], false), immediate);
    assert_eq!(choice(vec![fifo], false), fifo);
}

#[test]
fn respects_the_surface_limits() {
    let details = |current_extent, max_image_count| SwapChainSupportDetails {
        capabilities: VkSurfaceCapabilitiesKHR {
            min_image_count: 2,
            max_image_count,
            current_extent,
            min_image_extent: VkExtent2D::new(16, 16),
            max_image_extent: VkExtent2D::new(1024, 1024),
            supported_composite_alpha: VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR,
            ..Default::default()
        },
        ..Default::default()
    };
    let size = |details: &SwapChainSupportDetails, width, height| SwapChainSelector::select_extent(details, width, height).map(|size| (size.width(), size.height()));

    // La surface impose sa taille, ou laisse choisir dans ses limites.
    let fixed = details(VkExtent2D::new(800, 600), 0);
    assert!(matches!(size(&fixed, 64, 64), Ok((800, 600))));
    let free = details(VkExtent2D::new(u32::MAX, u32::MAX), 0);
    assert!(matches!(size(&free, 8, 4096), Ok((16, 1024))));

    // Fenêtre réduite, dans les deux cas.
    assert!(matches!(size(&details(VkExtent2D::new(0, 0), 0), 64, 64), Err(VkError::SwapChainZeroExtent)));
    assert!(matches!(size(&free, 0, 0), Err(VkError::SwapChainZeroExtent)));

    // `max_image_count` à 0 veut dire : pas de limite.
    assert_eq!(SwapChainSelector::select_image_count(&fixed), 3);
    assert_eq!(SwapChainSelector::select_image_count(&details(VkExtent2D::new(800, 600), 2)), 2);

    assert_eq!(SwapChainSelector::select_composite_alpha(&fixed), VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR);
}
