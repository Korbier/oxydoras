//! Exemple : laisser toolkit choisir le GPU et ses familles de queues, selon les options voulues.
//!
//! `016_toolkit_swapchain.rs` fait la même chose avec une surface.

mod common;

use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use common::load_vulkan;
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::{VK_VERSION_1_1, VK_VERSION_1_3};
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkCommandBufferUsageFlags, VkQueryResultFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_query_pool_create_info::VkQueryPoolCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBool32;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_flags::VkPipelineStageFlags2;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::device_selector::DeviceSelector;
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::wrappers::{RawCommandPool, RawCommandPoolDescription, RawDebugger, RawDebuggerDescription, RawInstance, RawInstanceDescription};

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(severity: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut std::ffi::c_void) -> VkBool32 {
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
fn selects_a_gpu() -> Result<(), VkError> {
    let vulkan = load_vulkan();
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"choix du GPU",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
        debugger: None,
    };
    let instance = Arc::new(RawInstance::new(&vulkan, &description)?);
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = RawDebugger::new(&instance, &unsafe { RawDebuggerDescription::new(receive) })?;

    // Un refus dit ce qui manque, que l'on passe par le choix automatique ou non.
    let extensions = [VkName::new(c"VK_EXT_does_not_exist")];
    let impossible = DeviceDescription { extensions: &extensions, ..Default::default() };
    let error = DeviceSelector::select(&instance, None, &impossible).unwrap_err();
    assert!(error.to_string().contains("VK_EXT_does_not_exist"), "{error}");
    let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
    assert!(matches!(Device::new(physical_device, &impossible), Err(VkError::PhysicalDeviceExtensionNotSupported { .. })));

    // La description revient avec les familles de queues du GPU choisi. Les options demandées restent.
    let (physical_device, description) = DeviceSelector::select(&instance, None, &DeviceDescription { use_draw_indirect_first_instance: true, ..Default::default() })?;
    assert!(description.use_draw_indirect_first_instance);
    let family = physical_device.raw_physical_device().queue_families()[description.graphic_queue_family as usize].properties.clone();
    assert!(family.queue_flags.is_graphics() && family.queue_flags.is_compute());
    let device = Device::new(physical_device, &description)?;

    if family.timestamp_valid_bits > 0 {
        let [start, end] = measure(&device, description.graphic_queue_family)?;
        assert!(start <= end);
    }

    drop(device);
    drop(debugger);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

/// Un GPU trop ancien ne se trouve pas facilement : on vérifie au moins ce que dit l'erreur.
#[test]
fn reports_the_gpu_version() {
    let error = VkError::PhysicalDeviceVersionTooOld { version: VK_VERSION_1_1 };
    assert!(error.to_string().contains("1.1"), "{error}");
}

/// Deux timestamps à la suite. `vk_cmd_write_timestamp_2` exige `synchronization2`, que `Device` active toujours. `008_timestamp.rs` explique les timestamps.
fn measure(device: &Device, family: u32) -> Result<[u64; 2], VkError> {
    let (vk, v1_3) = (device.raw().vulkan().v1_0(), device.raw().vulkan().v1_3());
    let handle = device.raw().handle();
    let command_pool = Arc::new(RawCommandPool::new(device.raw(), &RawCommandPoolDescription { queue_family_index: family })?);
    let command_buffer = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    let command_buffers = [command_buffer.handle()];

    let mut query_pool = VkNonDispatchableHandle::null();
    let mut timestamps = [0u64; 2];
    // SAFETY: les handles viennent de ce device, `timestamps` a la place des deux valeurs, et le GPU a fini avant la destruction.
    unsafe {
        vk.vk_create_query_pool(&handle, &VkQueryPoolCreateInfo::default().query_count(2), &mut query_pool).into_result()?;
        vk.vk_begin_command_buffer(&command_buffers[0], &VkCommandBufferBeginInfo::default().flags(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT)).into_result()?;
        vk.vk_cmd_reset_query_pool(&command_buffers[0], query_pool, 0, 2);
        v1_3.vk_cmd_write_timestamp_2(&command_buffers[0], VkPipelineStageFlags2::VK_PIPELINE_STAGE_2_NONE, query_pool, 0);
        v1_3.vk_cmd_write_timestamp_2(&command_buffers[0], VkPipelineStageFlags2::VK_PIPELINE_STAGE_2_COPY_BIT, query_pool, 1);
        vk.vk_end_command_buffer(&command_buffers[0]).into_result()?;
        vk.vk_queue_submit(&device.graphic_queue().handle(), &[VkSubmitInfo::default().command_buffers(&command_buffers)], VkNonDispatchableHandle::null()).into_result()?;
        device.raw().wait_idle()?;
        vk.vk_get_query_pool_results(&handle, query_pool, 0, 2, size_of_val(&timestamps), timestamps.as_mut_ptr().cast(), size_of::<u64>() as u64, VkQueryResultFlags::VK_QUERY_RESULT_64_BIT).into_result()?;
        vk.vk_destroy_query_pool(&handle, query_pool);
    }
    Ok(timestamps)
}
