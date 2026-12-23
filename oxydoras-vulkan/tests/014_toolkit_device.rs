//! Exemple : créer un device et ses queues avec toolkit.
//!
//! `013_wrappers.rs` crée le device avec le wrapper `RawDevice`.

mod commun;

use std::ffi::CStr;
use std::sync::Mutex;

use commun::charger_vulkan;
use oxydoras_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBool32;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::instance::{RawInstance, RawInstanceDescription};
use oxydoras_vulkan::wrappers::physical_device::RawPhysicalDevice;

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn recevoir(severite: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, donnees: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut std::ffi::c_void) -> VkBool32 {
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
fn cree_un_device_et_ses_queues() -> Result<(), VkError> {
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME), VkName::new(KHR_SURFACE_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"test du device de toolkit",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
    };
    let vulkan = charger_vulkan();
    let instance = RawInstance::new(&vulkan, &description)?;
    let vulkan = vulkan.for_instance(&instance.handle())?;
    let debugger = RawDebugger::new(&vulkan, &instance, RawDebuggerDescription { callback: Some(recevoir) })?;
    let handle = *instance.enumerate_physical_devices(&vulkan)?.first().expect("aucun pilote Vulkan trouvé");

    let extensions = [VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)];
    let options = [
        DeviceDescription::default(),
        DeviceDescription { extensions: &extensions, ..Default::default() },
        DeviceDescription { use_bindless_descriptor: true, ..Default::default() },
        DeviceDescription { use_dynamic_rendering: true, ..Default::default() },
    ];
    for option in options {
        let physical_device = RawPhysicalDevice::from_handle(&vulkan, handle)?;
        if option.use_bindless_descriptor && !physical_device.support_descriptor_indexing_features() {
            continue;
        }

        // Une seule famille pour les quatre queues, comme sur un GPU intégré.
        let famille = physical_device.queue_families().iter().position(|famille| famille.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
        let description = DeviceDescription {
            graphic_queue_indice: famille,
            transfer_queue_indice: famille,
            compute_queue_indice: famille,
            present_queue_indice: famille,
            ..option
        };

        let device = Device::new(&vulkan, physical_device, &description)?;
        let vulkan = vulkan.for_device(&device.raw().handle())?;

        for queue in [device.raw_graphic_queue(), device.raw_transfer_queue(), device.raw_present_queue(), device.raw_compute_queue()] {
            assert!(!queue.handle().is_null());
            device.raw().queue_wait_idle(&vulkan, &queue.handle())?;
        }
        device.raw().destroy(&vulkan);
    }

    debugger.destroy(&vulkan, &instance)?;
    instance.destroy(&vulkan);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}
