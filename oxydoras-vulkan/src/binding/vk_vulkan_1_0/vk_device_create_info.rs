use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDeviceCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use std::ffi::{c_char, c_void};
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkDeviceCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkDeviceCreateFlags,
    pub queue_create_info_count: u32,
    pub p_queue_create_infos: *const VkDeviceQueueCreateInfo,
    pub enabled_layer_count: u32, //Deprecated and ignored
    pub pp_enabled_layer_names: *const *const c_char, //Deprecated and ignored
    pub enabled_extension_count: u32,
    pub pp_enabled_extension_names: *const *const c_char,
    pub p_enabled_features: *const VkPhysicalDeviceFeatures,
}

impl VkDeviceCreateInfo {
    pub fn queue_create_infos(mut self, queue_create_infos: &[VkDeviceQueueCreateInfo]) -> Self {
        self.queue_create_info_count = queue_create_infos.len() as _;
        self.p_queue_create_infos = queue_create_infos.as_ptr();
        self
    }

    pub fn enabled_extension_names(mut self, names: &[*const c_char]) -> Self {
        self.enabled_extension_count = names.len() as _;
        self.pp_enabled_extension_names = names.as_ptr();
        self
    }

    pub fn enabled_features(mut self, features: &VkPhysicalDeviceFeatures) -> Self {
        self.p_enabled_features = features;
        self
    }
}

impl Default for VkDeviceCreateInfo {
    fn default() -> Self {
        VkDeviceCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkDeviceCreateFlags::default(),
            queue_create_info_count: 0,
            p_queue_create_infos: ptr::null(),
            enabled_layer_count: 0,
            pp_enabled_layer_names: ptr::null(),
            enabled_extension_count: 0,
            pp_enabled_extension_names: ptr::null(),
            p_enabled_features: ptr::null(),
        }
    }
}
