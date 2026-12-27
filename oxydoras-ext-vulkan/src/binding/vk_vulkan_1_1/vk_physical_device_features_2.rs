use std::ffi::c_void;
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next, impl_tagged_structure};
use crate::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceFeatures2<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *mut c_void,
    pub features: VkPhysicalDeviceFeatures,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPhysicalDeviceFeatures2<'a> {
    pub fn features(mut self, features: VkPhysicalDeviceFeatures) -> Self {
        self.features = features;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPhysicalDeviceFeatures2<'_> {
    fn default() -> Self {
        VkPhysicalDeviceFeatures2 {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2,
            p_next: ptr::null_mut(),
            features: VkPhysicalDeviceFeatures::default(),
            _marker: PhantomData,
        }
    }
}

impl_tagged_structure!(VkPhysicalDeviceFeatures2);

// SAFETY: `structextends` de vk.xml. La même durée de vie `'a` des deux côtés est nécessaire avec `KEEPS_CHAIN`.
unsafe impl<'a> VkExtends<VkDeviceCreateInfo<'a>> for VkPhysicalDeviceFeatures2<'a> {
    const KEEPS_CHAIN: bool = true;
}
