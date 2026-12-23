use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_extension_properties::VkExtensionProperties;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;
use crate::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;
use crate::binding::vk_vulkan_1_1::vk_physical_device_properties_2::VkPhysicalDeviceProperties2;
use crate::binding::vk_vulkan_1_1::vk_queue_family_properties_2::VkQueueFamilyProperties2;
use std::ffi::CStr;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_physical_device_memory_properties::VkPhysicalDeviceMemoryProperties;
use crate::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use crate::errors::vk_error::VkError;

#[derive(Debug, Default)]
pub struct RawPhysicalDevice {
    pub(crate) vk_handle: VkHandle,

    pub(crate) extension_properties: Vec<VkExtensionProperties>,
    pub(crate) queue_families: Vec<VkQueueFamilyProperties2>,
    pub(crate) memory_properties: VkPhysicalDeviceMemoryProperties,

    pub(crate) properties: VkPhysicalDeviceProperties,
    pub(crate) features: VkPhysicalDeviceFeatures,
    pub(crate) dynamic_rendering_features: VkPhysicalDeviceDynamicRenderingFeatures,
    pub(crate) descriptor_indexing_features: VkPhysicalDeviceDescriptorIndexingFeatures,
}

impl RawPhysicalDevice {

    pub fn from_handle(vk_vulkan: &VkVulkan, physical_device_handle: VkHandle) -> Result<Self, VkError> {
 
        let (mut features, mut dynamic_rendering_features, mut descriptor_indexing_features) = Self::retrieve_features(vk_vulkan, &physical_device_handle)?;
      
        Ok(RawPhysicalDevice {
            vk_handle: physical_device_handle,
            extension_properties: vk_vulkan.v1_0().vk_enumerate_device_extension_properties(&physical_device_handle)?,
            queue_families: vk_vulkan.v1_1().vk_get_physical_device_queue_family_properties_2(&physical_device_handle),
            memory_properties: Self::retrieve_memory_properties(vk_vulkan, &physical_device_handle)?,
            properties: Self::retrieve_properties(vk_vulkan, &physical_device_handle)?,
            features,
            dynamic_rendering_features,
            descriptor_indexing_features,
        })
        
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    pub fn properties(&self) -> &VkPhysicalDeviceProperties {
        &self.properties
    }

    pub fn features(&self) -> &VkPhysicalDeviceFeatures {
        &self.features
    }

    pub fn queue_families(&self) -> &[VkQueueFamilyProperties2] {
        &self.queue_families
    }

    pub fn memory_properties(&self) -> &VkPhysicalDeviceMemoryProperties {
        &self.memory_properties
    }

}

impl RawPhysicalDevice {
    fn retrieve_features(vk_vulkan: &VkVulkan, physical_device_handle: &VkHandle) -> Result<(VkPhysicalDeviceFeatures, VkPhysicalDeviceDynamicRenderingFeatures, VkPhysicalDeviceDescriptorIndexingFeatures), VkError> {
        
        let mut dynamic_rendering_features = VkPhysicalDeviceDynamicRenderingFeatures::default();
        let mut descriptor_indexing_features = VkPhysicalDeviceDescriptorIndexingFeatures::default();
        let mut features = VkPhysicalDeviceFeatures2::default()
            .push_next(&mut dynamic_rendering_features)
            .push_next(&mut descriptor_indexing_features);

        vk_vulkan.v1_1().vk_get_physical_device_features_2(physical_device_handle, &mut features);

        Ok((features.features, dynamic_rendering_features, descriptor_indexing_features))

    }

    fn retrieve_memory_properties(vk_vulkan: &VkVulkan, physical_device_handle: &VkHandle) -> Result<VkPhysicalDeviceMemoryProperties, VkError> {
        let mut memory_properties = VkPhysicalDeviceMemoryProperties::default();
        vk_vulkan.v1_0().vk_get_physical_device_memory_properties(physical_device_handle, &mut memory_properties);
        Ok(memory_properties)
    }

    fn retrieve_properties(vk_vulkan: &VkVulkan, physical_device_handle: &VkHandle) -> Result<VkPhysicalDeviceProperties, VkError> {
        let mut properties = VkPhysicalDeviceProperties::default();
        vk_vulkan.v1_0().vk_get_physical_device_properties(physical_device_handle, &mut properties);
        Ok(properties)
    }

}
