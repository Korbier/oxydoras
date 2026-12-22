use std::ffi::c_void;
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceFeatures2 {
    pub s_type: VkInfoStructureType,
    pub p_next: *mut c_void,
    pub features: VkPhysicalDeviceFeatures,
}

impl Default for VkPhysicalDeviceFeatures2 {
    fn default() -> Self {
        VkPhysicalDeviceFeatures2 {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2,
            p_next: ptr::null_mut(),
            features: VkPhysicalDeviceFeatures::default(),
        }
    }
}
