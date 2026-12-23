//! Exemple : créer un swapchain avec les wrappers, le recréer pour changer de taille, et le laisser détruire tout ce dont il dépend.
//!
//! `007_swapchain.rs` fait la même chose avec le binding seul, puis présente une image. Comme lui, ce test est ignoré
//! si le pilote ne propose pas `VK_EXT_headless_surface`.

mod commun;

use std::ffi::{CStr, c_void};
use std::ptr;
use std::sync::{Arc, Mutex};

use commun::{charger_vulkan, extension_disponible, verifier};
use oxydoras_vulkan::binding::VkVoidResult;
use oxydoras_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkResult};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::instance::{RawInstance, RawInstanceDescription};
use oxydoras_vulkan::wrappers::surface::RawSurface;
use oxydoras_vulkan::wrappers::swap_chain::{RawSwapChain, RawSwapChainDescription};

const EXT_HEADLESS_SURFACE_NAME: &CStr = c"VK_EXT_headless_surface";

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

/// Dans le moteur, c'est la fenêtre qui fournit la surface.
fn creer_surface_sans_fenetre(instance: &RawInstance) -> VkNonDispatchableHandle {
    #[repr(C)]
    struct HeadlessSurfaceCreateInfo {
        s_type: VkInfoStructureType,
        p_next: *const c_void,
        flags: u32,
    }
    type Creer = unsafe extern "system" fn(VkHandle, *const HeadlessSurfaceCreateInfo, *const c_void, *mut VkNonDispatchableHandle) -> VkResult;

    let creer = instance.vulkan().v1_0().vk_get_instance_proc_addr(&instance.handle(), c"vkCreateHeadlessSurfaceEXT");

    // SAFETY: `Creer` est la signature de la fonction, et l'extension est activée.
    let creer = unsafe { std::mem::transmute::<VkVoidResult, Option<Creer>>(creer) }.expect("surface sans fenêtre");
    let info = HeadlessSurfaceCreateInfo { s_type: VkInfoStructureType(1_000_256_000), p_next: ptr::null(), flags: 0 };
    let mut surface = VkNonDispatchableHandle::null();

    // SAFETY: les pointeurs sont valides pendant l'appel.
    verifier(unsafe { creer(instance.handle(), &info, ptr::null(), &mut surface) }, "vkCreateHeadlessSurfaceEXT");
    surface
}

#[test]
fn le_swapchain_garde_ses_parents_en_vie() -> Result<(), VkError> {
    let vulkan = charger_vulkan();
    if !extension_disponible(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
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
    };
    let instance = Arc::new(RawInstance::new(&vulkan, &description)?);
    let debugger = RawDebugger::new(&instance, RawDebuggerDescription { callback: Some(recevoir) })?;

    // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
    let surface = Arc::new(unsafe { RawSurface::from_handle(&instance, creer_surface_sans_fenetre(&instance)) }?);

    // Ce que la surface accepte, avec ce GPU.
    let handle = *instance.enumerate_physical_devices()?.first().expect("aucun pilote Vulkan trouvé");
    let physical_device = PhysicalDevice::new(&instance, handle)?;
    let famille = physical_device.raw_physical_device().queue_families().iter().position(|famille| famille.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
    let khr_surface = instance.vulkan().khr_surface()?;
    let mut presentable = VkBool32::VK_FALSE;
    khr_surface.vk_get_physical_device_surface_support_khr(&handle, famille, surface.handle(), &mut presentable).into_result()?;
    assert!(presentable.as_bool());
    let mut capacites = VkSurfaceCapabilitiesKHR::default();
    khr_surface.vk_get_physical_device_surface_capabilities_khr(&handle, surface.handle(), &mut capacites).into_result()?;
    let formats = khr_surface.vk_get_physical_device_surface_formats_khr(&handle, surface.handle())?;

    let extensions = [VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)];
    let description = DeviceDescription {
        graphic_queue_indice: famille,
        transfer_queue_indice: famille,
        compute_queue_indice: famille,
        present_queue_indice: famille,
        extensions: &extensions,
        ..Default::default()
    };
    let device = Device::new(&instance, physical_device, &description)?;

    let description = RawSwapChainDescription {
        surface_format: formats[0],
        present_mode: VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR, // garanti partout
        image_extent: VkExtent2D::new(64, 64),
        min_image_count: capacites.min_image_count,
        pre_transform: capacites.current_transform,
        composite_alpha: VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR,
        old_swapchain: None,
        queue_present_family: famille,
        queue_graphic_family: famille,
    };
    assert!(capacites.supported_composite_alpha.contains(description.composite_alpha));
    let ancien = RawSwapChain::new(device.raw(), &surface, &description)?;

    // La fenêtre change de taille : le nouveau swapchain remplace l'ancien, que l'on détruit quand le GPU a fini.
    let description = RawSwapChainDescription { image_extent: VkExtent2D::new(128, 128), old_swapchain: Some(&ancien), ..description };
    let swap_chain = RawSwapChain::new(device.raw(), &surface, &description)?;
    device.raw().wait_idle()?;
    drop(ancien);
    assert!(swap_chain.get_image_count() >= capacites.min_image_count);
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
