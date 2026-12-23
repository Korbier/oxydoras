use std::{ptr};
use crate::binding::vk_allocator::AllocationCallbacks;
use crate::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackEXT, VkDebugUtilsMessengerCreateInfoEXT};
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::Instance;

type VkCreateDebugUtilsMessengerEXT = unsafe extern "system" fn(
    instance: VkHandle,
    p_create_info: *const VkDebugUtilsMessengerCreateInfoEXT,
    p_allocator: *const AllocationCallbacks,
    p_messenger: *mut VkNonDispatchableHandle,
) -> VkResult;

pub type VkDestroyDebugUtilsMessengerEXT = unsafe extern "system" fn(
    instance: VkHandle,
    messenger: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

#[derive(Debug, Clone, Copy)]
pub struct DebuggerDescription {
    pub callback: VkDebugUtilsMessengerCallbackEXT
}

#[derive(Debug, Default)]
pub struct Debugger {
    pub(crate) vk_handle: VkNonDispatchableHandle,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
///
/// destroy(...)
///     Releases the Vulkan resource.
impl Debugger {

    pub fn new(vk_vulkan: &VkVulkan, instance: &Instance, description: DebuggerDescription) -> Result<Self, VkError> {

        let mut debugger = Debugger::default();

        let debug_utils_messenger_create_info = VkDebugUtilsMessengerCreateInfoEXT::default()
            .pfn_user_callback(description.callback);

        unsafe {
            let proc_create_debug_utils_messenger_ext : VkCreateDebugUtilsMessengerEXT = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance.vk_handle, b"vkCreateDebugUtilsMessengerEXT\0");
            proc_create_debug_utils_messenger_ext(instance.vk_handle, &debug_utils_messenger_create_info, ptr::null(), &mut debugger.vk_handle,);
        }

        Ok(debugger)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, instance: &Instance) {
        unsafe {
            let proc_destroy_debug_utils_messenger_ext : VkDestroyDebugUtilsMessengerEXT = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance.vk_handle, b"vkDestroyDebugUtilsMessengerEXT\0");
            proc_destroy_debug_utils_messenger_ext(instance.vk_handle, self.handle(), ptr::null(),);
        }
    }

}
