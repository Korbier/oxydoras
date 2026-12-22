use std::ffi::c_void;
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_queue_family_properties::VkQueueFamilyProperties;

#[repr(C)]
#[derive(Debug)]
pub struct VkQueueFamilyProperties2 {
    pub s_type: VkInfoStructureType,
    pub p_next: *mut c_void,
    pub properties: VkQueueFamilyProperties,
}

impl Default for VkQueueFamilyProperties2 {
    fn default() -> Self {
        VkQueueFamilyProperties2 {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_QUEUE_FAMILY_PROPERTIES_2,
            p_next: ptr::null_mut(),
            properties: VkQueueFamilyProperties::default(),
        }
    }
}

impl Clone for VkQueueFamilyProperties2 {
    fn clone(&self) -> Self {
        VkQueueFamilyProperties2 {
            s_type: self.s_type,
            p_next: ptr::null_mut(),
            properties: self.properties.clone(),
        }
    }
}
