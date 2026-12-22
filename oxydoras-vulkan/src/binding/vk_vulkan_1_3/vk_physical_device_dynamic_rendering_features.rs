use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceDynamicRenderingFeatures {
    pub s_type: VkInfoStructureType,
    pub p_next: *mut c_void,
    pub dynamic_rendering: VkBool32
}

impl VkPhysicalDeviceDynamicRenderingFeatures {
    pub fn enabled() -> Self {
        VkPhysicalDeviceDynamicRenderingFeatures {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES,
            p_next: std::ptr::null_mut(),
            dynamic_rendering: VkBool32::VK_TRUE
        }
    }
}

impl Default for VkPhysicalDeviceDynamicRenderingFeatures {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES,
            p_next: std::ptr::null_mut(),
            dynamic_rendering: VkBool32::VK_FALSE,
        }
    }
}