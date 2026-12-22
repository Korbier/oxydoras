use crate::binding::vk_extension::vk_debug_utils::vk_flags::{
    VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT,
    VkDebugUtilsMessengerCallbackDataFlagsEXT, VkDebugUtilsMessengerCreateFlagsEXT,
};
use crate::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkObjectType};
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::binding::vk_chain::{impl_extends, impl_tagged_structure};
use crate::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use std::ffi::{c_char, c_void};
use std::marker::PhantomData;
use std::ptr;

/// `p_user_data` est rendu tel quel au callback : il doit rester valable jusqu'à la destruction du messager.
#[repr(C)]
#[derive(Debug)]
pub struct VkDebugUtilsMessengerCreateInfoEXT<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkDebugUtilsMessengerCreateFlagsEXT,
    pub message_severity: VkDebugUtilsMessageSeverityFlagBitsEXT,
    pub message_type: VkDebugUtilsMessageTypeFlagBitsEXT,
    pub pfn_user_callback: VkDebugUtilsMessengerCallbackEXT,
    pub p_user_data: *mut c_void,
    _marker: PhantomData<&'a ()>,
}

impl VkDebugUtilsMessengerCreateInfoEXT<'_> {
    pub fn message_severity(mut self, severity: VkDebugUtilsMessageSeverityFlagBitsEXT) -> Self {
        self.message_severity = severity;
        self
    }

    pub fn message_type(mut self, message_type: VkDebugUtilsMessageTypeFlagBitsEXT) -> Self {
        self.message_type = message_type;
        self
    }

    pub fn pfn_user_callback(mut self, callback: VkDebugUtilsMessengerCallbackEXT) -> Self {
        self.pfn_user_callback = callback;
        self
    }
}

impl Default for VkDebugUtilsMessengerCreateInfoEXT<'_> {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT,
            p_next: ptr::null(),
            flags: VkDebugUtilsMessengerCreateFlagsEXT::default(),
            message_severity:
                VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT
                | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT
                | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT,
            message_type:
                VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT
                | VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT
                | VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT,
            pfn_user_callback: None,
            p_user_data: ptr::null_mut(),
            _marker: PhantomData,
        }
    }
}

impl_tagged_structure!(VkDebugUtilsMessengerCreateInfoEXT);
impl_extends!(VkDebugUtilsMessengerCreateInfoEXT => VkInstanceCreateInfo);

pub type VkDebugUtilsMessengerCallbackEXT = Option<
    unsafe extern "system" fn(
        message_severity: VkDebugUtilsMessageSeverityFlagBitsEXT,
        message_types: VkDebugUtilsMessageTypeFlagBitsEXT,
        p_callback_data: *const VkDebugUtilsMessengerCallbackDataEXT,
        p_user_data: *mut c_void,
    ) -> VkBool32,
>;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct VkDebugUtilsMessengerCallbackDataEXT {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkDebugUtilsMessengerCallbackDataFlagsEXT,
    pub p_message_id_name: *const c_char,
    pub message_id_number: i32,
    pub p_message: *const c_char,
    pub queue_label_count: u32,
    pub p_queue_labels: *const VkDebugUtilsLabelEXT,
    pub cmd_buf_label_count: u32,
    pub p_cmd_buf_labels: *const VkDebugUtilsLabelEXT,
    pub object_count: u32,
    pub p_objects: *const VkDebugUtilsObjectNameInfoEXT,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct VkDebugUtilsLabelEXT {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub p_label_name: *const c_char,
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct VkDebugUtilsObjectNameInfoEXT {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub object_type: VkObjectType,
    pub object_handle: u64,
    pub p_object_name: *const c_char,
}
