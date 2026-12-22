use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::marker::PhantomData;
use crate::binding::vk_chain::{impl_extends, impl_tagged_structure};
use crate::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use crate::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceSynchronization2Features<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *mut c_void,
    pub synchronization2: VkBool32,
    _marker: PhantomData<&'a ()>,
}

impl VkPhysicalDeviceSynchronization2Features<'_> {
    pub fn synchronization2(mut self, synchronization2: VkBool32) -> Self {
        self.synchronization2 = synchronization2;
        self
    }
}

impl VkPhysicalDeviceSynchronization2Features<'_> {
    pub fn enabled() -> Self {
        Self {
            synchronization2: VkBool32::VK_TRUE,
            ..Self::default()
        }
    }
}

impl Default for VkPhysicalDeviceSynchronization2Features<'_> {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES,
            p_next: std::ptr::null_mut(),
            synchronization2: VkBool32::VK_FALSE,
            _marker: PhantomData,
        }
    }
}

impl_tagged_structure!(VkPhysicalDeviceSynchronization2Features);
impl_extends!(VkPhysicalDeviceSynchronization2Features => VkDeviceCreateInfo, VkPhysicalDeviceFeatures2);
