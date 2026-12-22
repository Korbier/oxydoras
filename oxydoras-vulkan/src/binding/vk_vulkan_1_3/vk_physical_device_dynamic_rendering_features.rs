use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::marker::PhantomData;
use crate::binding::vk_chain::{impl_extends, impl_tagged_structure};
use crate::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use crate::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceDynamicRenderingFeatures<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *mut c_void,
    pub dynamic_rendering: VkBool32,
    _marker: PhantomData<&'a ()>,
}

impl VkPhysicalDeviceDynamicRenderingFeatures<'_> {
    pub fn dynamic_rendering(mut self, dynamic_rendering: VkBool32) -> Self {
        self.dynamic_rendering = dynamic_rendering;
        self
    }
}

impl VkPhysicalDeviceDynamicRenderingFeatures<'_> {
    pub fn enabled() -> Self {
        Self {
            dynamic_rendering: VkBool32::VK_TRUE,
            ..Self::default()
        }
    }
}

impl Default for VkPhysicalDeviceDynamicRenderingFeatures<'_> {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES,
            p_next: std::ptr::null_mut(),
            dynamic_rendering: VkBool32::VK_FALSE,
            _marker: PhantomData,
        }
    }
}

impl_tagged_structure!(VkPhysicalDeviceDynamicRenderingFeatures);
impl_extends!(VkPhysicalDeviceDynamicRenderingFeatures => VkDeviceCreateInfo, VkPhysicalDeviceFeatures2);
