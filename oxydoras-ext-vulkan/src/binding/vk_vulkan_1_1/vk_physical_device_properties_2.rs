use std::ffi::c_void;
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceProperties2<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *mut c_void,
    pub properties: VkPhysicalDeviceProperties,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPhysicalDeviceProperties2<'a> {
    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPhysicalDeviceProperties2<'_> {
    fn default() -> Self {
        VkPhysicalDeviceProperties2 {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2,
            p_next: ptr::null_mut(),
            properties: VkPhysicalDeviceProperties::default(),
            _marker: PhantomData,
        }
    }
}
