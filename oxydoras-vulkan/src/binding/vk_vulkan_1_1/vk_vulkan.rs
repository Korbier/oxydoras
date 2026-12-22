use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;
use crate::binding::vk_vulkan_1_1::vk_physical_device_properties_2::VkPhysicalDeviceProperties2;
use crate::binding::vk_vulkan_1_1::vk_queue_family_properties_2::VkQueueFamilyProperties2;
use crate::binding::{two_step_call_void, VkVoidResult};

#[derive(Debug)]
pub struct VkVulkan {
    pub vk_get_physical_device_properties_2: VkGetPhysicalDeviceProperties2,
    pub vk_get_physical_device_features_2: VkGetPhysicalDeviceFeatures2,
    pub vk_get_physical_device_queue_family_properties_2: VkGetPhysicalDeviceQueueFamilyProperties2,
}

impl VkVulkan {
    pub fn new(vk_library: &VkLibrary) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_get_physical_device_properties_2: unsafe { vk_library.get(c"vkGetPhysicalDeviceProperties2")? },
            vk_get_physical_device_features_2: unsafe { vk_library.get(c"vkGetPhysicalDeviceFeatures2")? },
            vk_get_physical_device_queue_family_properties_2: unsafe { vk_library.get(c"vkGetPhysicalDeviceQueueFamilyProperties2")? },
        })
    }
}

type VkGetPhysicalDeviceProperties2 = unsafe extern "system" fn(
    physical_device: *const u8,
    p_properties: &mut VkPhysicalDeviceProperties2,
) -> VkVoidResult;

type VkGetPhysicalDeviceFeatures2 = unsafe extern "system" fn(
    physical_device: *const u8,
    p_properties: &mut VkPhysicalDeviceFeatures2,
) -> VkVoidResult;

type VkGetPhysicalDeviceQueueFamilyProperties2 = unsafe extern "system" fn(
    physical_device: *const u8,
    p_queue_family_property_count: *mut u32,
    p_queue_family_properties: *mut VkQueueFamilyProperties2,
) -> VkVoidResult;

impl VkVulkan {
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceProperties2.html>"]
    pub fn vk_get_physical_device_properties_2(&self, handle: &VkHandle, physical_device_properties: &mut VkPhysicalDeviceProperties2,) -> VkVoidResult {
        unsafe {
            (self.vk_get_physical_device_properties_2)(handle.raw_ptr(), physical_device_properties)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceFeatures2.html>"]
    pub fn vk_get_physical_device_features_2(&self, handle: &VkHandle, physical_device_features: &mut VkPhysicalDeviceFeatures2,) -> VkVoidResult {
        unsafe {
            (self.vk_get_physical_device_features_2)(handle.raw_ptr(), physical_device_features)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceProperties2.html>"]
    pub fn vk_get_physical_device_queue_family_properties_2(&self, physical_device: &VkHandle, queue_family_properties: &mut Vec<VkQueueFamilyProperties2>,) {
        two_step_call_void(|count, data| unsafe {
            (self.vk_get_physical_device_queue_family_properties_2)(physical_device.raw_ptr(), count, data,)
        })
        .unwrap()
        .iter()
        .for_each(|properties| {
            queue_family_properties.push(properties.clone());
        })
    }
}
