use crate::binding::vk_allocator::AllocationCallbacks;
use crate::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{
    VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT,
};
use crate::binding::vk_extension::vk_debug_utils::vk_flags::{
    VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT,
};
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::borrow::Cow;
use std::ffi::{CStr, c_void};
use std::fmt::{Display, Formatter};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;

#[derive(Debug)]
pub struct VkExtension {
    pub vk_handle: VkNonDispatchableHandle,
    pub vk_create_debug_utils_messenger: VkCreateDebugUtilsMessengerEXT,
    pub vk_destroy_debug_utils_messenger: VkDestroyDebugUtilsMessengerEXT,
}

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

impl VkExtension {

    pub fn new(vk_vulkan: &VkVulkan, instance_vk_handle: VkHandle) -> VkExtension {

        let debug_utils_messenger_create_info = VkDebugUtilsMessengerCreateInfoEXT::default()
            .pfn_user_callback(Some(vk_debug_callback));

        let mut vk_debug_utils = VkExtension {
            vk_handle: VkNonDispatchableHandle::default(),
            vk_create_debug_utils_messenger: vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_vk_handle, b"vkCreateDebugUtilsMessengerEXT\0"),
            vk_destroy_debug_utils_messenger: vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_vk_handle, b"vkDestroyDebugUtilsMessengerEXT\0"),
        };

        // SAFETY: vk_create_debug_utils_messenger is a valid Vulkan function pointer loaded
        // from the instance; all parameters are properly initialized above.
        unsafe {
            (vk_debug_utils.vk_create_debug_utils_messenger)(
                instance_vk_handle,
                &debug_utils_messenger_create_info,
                ptr::null(),
                &mut vk_debug_utils.vk_handle,
            );
        }

        vk_debug_utils

    }

    pub fn destroy(&self, instance_vk_handle: VkHandle) {
        // SAFETY: vk_destroy_debug_utils_messenger is a valid function pointer loaded in new();
        // vk_handle was created by new() and has not been previously destroyed.
        unsafe {
            (self.vk_destroy_debug_utils_messenger)(
                instance_vk_handle,
                self.vk_handle,
                ptr::null(),
            );
        }
    }
}

impl Display for VkExtension {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "VkDebugUtils @[{:?}]", self.vk_handle)
    }
}

unsafe extern "system" fn vk_debug_callback(
    message_severity: VkDebugUtilsMessageSeverityFlagBitsEXT,
    message_type: VkDebugUtilsMessageTypeFlagBitsEXT,
    p_callback_data: *const VkDebugUtilsMessengerCallbackDataEXT,
    _user_data: *mut c_void,
) -> VkBool32 {
    // SAFETY: Vulkan guarantees p_callback_data is non-null when this callback is invoked.
    let callback_data = unsafe { *p_callback_data };
    let message_id_number = callback_data.message_id_number;

    let message = if callback_data.p_message.is_null() {
        Cow::from("")
    } else {
        // SAFETY: p_message is non-null (checked above) and points to a valid
        // null-terminated C string provided by the Vulkan validation layer.
        unsafe { CStr::from_ptr(callback_data.p_message).to_string_lossy() }
    };

    println!("[{message_severity:?}][{message_type:?}][{message_id_number}]\n{message}");

    VkBool32::VK_FALSE
}
