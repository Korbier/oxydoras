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
    pub(crate) dynamic_rendering: bool,
    pub(crate) descriptor_indexing: bool,
}

impl RawPhysicalDevice {
    pub fn from_handle(vk_vulkan: &VkVulkan, physical_device_handle: VkHandle) -> Result<Self, VkError> {
        let mut properties = VkPhysicalDeviceProperties2::default();
        vk_vulkan.v1_1().vk_get_physical_device_properties_2(&physical_device_handle, &mut properties);

        // Les structures chaînées ne servent qu'à l'appel : seules leurs valeurs sont gardées, car leurs `p_next`
        // désignent ces variables locales.
        let mut dynamic_rendering_features = VkPhysicalDeviceDynamicRenderingFeatures::default();
        let mut descriptor_indexing_features = VkPhysicalDeviceDescriptorIndexingFeatures::default();
        let mut features = VkPhysicalDeviceFeatures2::default().push_next(&mut dynamic_rendering_features).push_next(&mut descriptor_indexing_features);
        vk_vulkan.v1_1().vk_get_physical_device_features_2(&physical_device_handle, &mut features);
        let features = features.features;

        let mut memory_properties = VkPhysicalDeviceMemoryProperties::default();
        vk_vulkan.v1_0().vk_get_physical_device_memory_properties(&physical_device_handle, &mut memory_properties);

        Ok(RawPhysicalDevice {
            vk_handle: physical_device_handle,
            extension_properties: vk_vulkan.v1_0().vk_enumerate_device_extension_properties(&physical_device_handle)?,
            queue_families: vk_vulkan.v1_1().vk_get_physical_device_queue_family_properties_2(&physical_device_handle),
            memory_properties,
            properties: properties.properties,
            features,
            dynamic_rendering: dynamic_rendering_features.dynamic_rendering.as_bool(),
            descriptor_indexing: Self::has_descriptor_indexing(&descriptor_indexing_features),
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

    pub fn find_memory_type(&self, type_filter: u32, properties: VkMemoryPropertyFlags) -> Result<u32, VkError> {
        for i in 0..self.memory_properties.memory_type_count {
            if (type_filter & (1 << i)) != 0 && (self.memory_properties.memory_types[i as usize].property_flags & properties) == properties {
                return Ok(i);
            }
        }

        Err(VkError::DeviceNoSuitableMemoryType { type_filter, properties })
    }
}

//Support methods
impl RawPhysicalDevice {
    pub fn supports_extension(&self, extension_name: &CStr) -> bool {
        self.extension_properties.iter().any(|properties| properties.name() == extension_name)
    }

    pub fn support_sampler_anysotropy(&self) -> bool {
        self.features().sampler_anisotropy.as_bool()
    }

    pub fn support_dynamic_rendering_features(&self) -> bool {
        self.dynamic_rendering
    }

    /// Vérifie que le GPU supporte l'ensemble des fonctionnalités "descriptor indexing" que
    /// `RawDevice::new` active systématiquement à la création du device logique (bindless).
    pub fn support_descriptor_indexing_features(&self) -> bool {
        self.descriptor_indexing
    }

    fn has_descriptor_indexing(features: &VkPhysicalDeviceDescriptorIndexingFeatures) -> bool {
        features.runtime_descriptor_array.as_bool()
            && features.descriptor_binding_partially_bound.as_bool()
            && features.descriptor_binding_sampled_image_update_after_bind.as_bool()
            && features.descriptor_binding_storage_buffer_update_after_bind.as_bool()
            && features.shader_sampled_image_array_non_uniform_indexing.as_bool()
            && features.descriptor_binding_variable_descriptor_count.as_bool()
    }
}
