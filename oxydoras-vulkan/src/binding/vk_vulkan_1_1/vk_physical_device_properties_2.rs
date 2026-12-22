use std::ffi::c_void;
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceProperties2 {
    pub s_type: VkInfoStructureType,
    pub p_next: *mut c_void,
    pub properties: VkPhysicalDeviceProperties,
}

impl Default for VkPhysicalDeviceProperties2 {
    fn default() -> Self {
        VkPhysicalDeviceProperties2 {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2,
            p_next: ptr::null_mut(),
            properties: VkPhysicalDeviceProperties::default(),
        }
    }
}
