//! Exemple : créer un swapchain avec toolkit, qui choisit les réglages selon la surface, puis le recréer.
//!
//! `015_wrappers_swapchain.rs` fait ces choix lui-même, avec le wrapper `RawSwapChain`. Comme lui, le premier test est
//! ignoré si le pilote ne propose pas `VK_EXT_headless_surface`. Les autres vérifient les choix sans pilote.

mod commun;

use std::ffi::{CStr, c_void};
use std::sync::{Arc, Mutex};

use commun::{EXT_HEADLESS_SURFACE_NAME, charger_vulkan, creer_surface_sans_fenetre, extension_disponible};
use oxydoras_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_types::{VkColorSpaceKHR, VkPresentModeKHR};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::toolkit::swap_chain::swap_chain_selector::SwapChainSelector;
use oxydoras_vulkan::toolkit::swap_chain::swap_chain_support_details::SwapChainSupportDetails;
use oxydoras_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::instance::{RawInstance, RawInstanceDescription};
use oxydoras_vulkan::wrappers::surface::RawSurface;

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn recevoir(severite: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, donnees: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    let fautes = VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
    if fautes.contains(severite) {
        // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
        let message = unsafe { CStr::from_ptr((*donnees).p_message) };
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(message.to_string_lossy().into_owned());
        }
    }
    VkBool32::VK_FALSE
}

#[test]
fn cree_et_recree_un_swapchain() -> Result<(), VkError> {
    let vulkan = charger_vulkan();
    if !extension_disponible(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
        return Ok(());
    }

    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME), VkName::new(KHR_SURFACE_NAME), VkName::new(EXT_HEADLESS_SURFACE_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"test du swapchain de toolkit",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
    };
    let instance = Arc::new(RawInstance::new(&vulkan, &description)?);
    // SAFETY: `recevoir` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = unsafe { RawDebugger::new(&instance, &RawDebuggerDescription { callback: Some(recevoir) }) }?;

    // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
    let surface = Arc::new(unsafe { RawSurface::from_handle(&instance, creer_surface_sans_fenetre(instance.vulkan(), &instance.handle())) }?);

    let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
    let handle = physical_device.raw_physical_device().handle();
    let famille = physical_device.raw_physical_device().queue_families().iter().position(|famille| famille.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
    let mut presentable = VkBool32::VK_FALSE;
    unsafe { instance.vulkan().khr_surface()?.vk_get_physical_device_surface_support_khr(&handle, famille, surface.handle(), &mut presentable) }.into_result()?;
    assert!(presentable.as_bool());

    let extensions = [VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)];
    let description = DeviceDescription {
        graphic_queue_indice: famille,
        transfer_queue_indice: famille,
        compute_queue_indice: famille,
        present_queue_indice: famille,
        extensions: &extensions,
        ..Default::default()
    };
    let device = Device::new(physical_device, &description)?;

    let description = SwapChainDescription {
        width: 64,
        height: 64,
        vsync: true,
        frame_count: 2,
        queue_present_family: famille,
        queue_graphic_family: famille,
        old_swap_chain: None,
    };
    let ancien = SwapChain::new(&device, &surface, &description)?;
    assert_eq!(ancien.raw_swap_chain().get_present_mode(), VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR);

    // Fenêtre réduite : pas de nouveau swapchain, et l'ancien reste valable.
    let reduite = SwapChain::new(&device, &surface, &SwapChainDescription { width: 0, height: 0, old_swap_chain: Some(&ancien), ..description });
    assert!(matches!(reduite, Err(VkError::SwapChainZeroExtent)));

    // Fenêtre rouverte, plus grande et sans vsync.
    let swap_chain = SwapChain::new(&device, &surface, &SwapChainDescription { width: 128, height: 96, vsync: false, old_swap_chain: Some(&ancien), ..description })?;
    device.raw().wait_idle()?;
    drop(ancien);
    assert_eq!((swap_chain.extent2d().width(), swap_chain.extent2d().height()), (128, 96));
    assert_eq!(swap_chain.images().len(), swap_chain.swap_chain_image_count() as usize);
    assert!(swap_chain.images().iter().all(|image| !image.handle().is_null() && !image.image_view_handle().is_null()));

    // Le swapchain garde en vie tout ce dont il dépend.
    drop(instance);
    drop(surface);
    drop(device);
    drop(swap_chain);
    drop(debugger);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

#[test]
fn choisit_un_format_srgb_si_possible() {
    let format = |format| VkSurfaceFormatKHR { format, color_space: VkColorSpaceKHR::VK_COLOR_SPACE_SRGB_NONLINEAR_KHR };
    let choix = |formats| SwapChainSelector::select_surface_format(&SwapChainSupportDetails { formats, ..Default::default() }).map(|choix| choix.format);
    let (bgra, rgba, unorm) = (format(VkFormat::VK_FORMAT_B8G8R8A8_SRGB), format(VkFormat::VK_FORMAT_R8G8B8A8_SRGB), format(VkFormat::VK_FORMAT_B8G8R8A8_UNORM));

    // L'ordre de préférence est le nôtre, pas celui de la liste du pilote.
    assert!(matches!(choix(vec![unorm, rgba, bgra]), Ok(VkFormat::VK_FORMAT_B8G8R8A8_SRGB)));
    assert!(matches!(choix(vec![unorm, rgba]), Ok(VkFormat::VK_FORMAT_R8G8B8A8_SRGB)));
    assert!(matches!(choix(vec![unorm]), Ok(VkFormat::VK_FORMAT_B8G8R8A8_UNORM))); // le cas de lavapipe
    assert!(matches!(choix(vec![]), Err(VkError::SwapChainNoSuitableSurfaceFormat)));
}

#[test]
fn choisit_le_mode_de_presentation() {
    let (fifo, relaxed) = (VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR, VkPresentModeKHR::VK_PRESENT_MODE_FIFO_RELAXED_KHR);
    let (mailbox, immediate) = (VkPresentModeKHR::VK_PRESENT_MODE_MAILBOX_KHR, VkPresentModeKHR::VK_PRESENT_MODE_IMMEDIATE_KHR);
    let choix = |present_modes, vsync| SwapChainSelector::select_present_mode(&SwapChainSupportDetails { present_modes, ..Default::default() }, vsync);

    assert_eq!(choix(vec![immediate, mailbox, fifo, relaxed], true), fifo);
    assert_eq!(choix(vec![immediate, mailbox, fifo], false), mailbox);
    assert_eq!(choix(vec![immediate, fifo], false), immediate);
    assert_eq!(choix(vec![fifo], false), fifo);
}

#[test]
fn respecte_les_limites_de_la_surface() {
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
    let taille = |details: &SwapChainSupportDetails, width, height| SwapChainSelector::select_extent(details, width, height).map(|taille| (taille.width(), taille.height()));

    // La surface impose sa taille, ou laisse choisir dans ses limites.
    let imposee = details(VkExtent2D::new(800, 600), 0);
    assert!(matches!(taille(&imposee, 64, 64), Ok((800, 600))));
    let libre = details(VkExtent2D::new(u32::MAX, u32::MAX), 0);
    assert!(matches!(taille(&libre, 8, 4096), Ok((16, 1024))));

    // Fenêtre réduite, dans les deux cas.
    assert!(matches!(taille(&details(VkExtent2D::new(0, 0), 0), 64, 64), Err(VkError::SwapChainZeroExtent)));
    assert!(matches!(taille(&libre, 0, 0), Err(VkError::SwapChainZeroExtent)));

    // `max_image_count` à 0 veut dire : pas de limite.
    assert_eq!(SwapChainSelector::select_image_count(&imposee, 3), 6);
    assert_eq!(SwapChainSelector::select_image_count(&details(VkExtent2D::new(800, 600), 4), 3), 4);

    assert_eq!(SwapChainSelector::select_composite_alpha(&imposee), VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR);
}
