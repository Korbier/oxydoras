use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_extension_properties::ExtensionProperties;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;
use crate::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;
use crate::binding::vk_vulkan_1_1::vk_physical_device_properties_2::VkPhysicalDeviceProperties2;
use crate::binding::vk_vulkan_1_1::vk_queue_family_properties_2::VkQueueFamilyProperties2;
use std::ffi::CStr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_physical_device_memory_properties::VkPhysicalDeviceMemoryProperties;
use crate::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use crate::errors::vk_error::VkError;

#[derive(Debug, Default)]
pub struct PhysicalDevice {

    pub(crate) vk_handle: VkHandle,

    pub(crate) extension_properties: Vec<ExtensionProperties>,
    pub(crate) queue_families: Vec<VkQueueFamilyProperties2>,
    pub(crate) memory_properties: VkPhysicalDeviceMemoryProperties,

    pub(crate) properties: VkPhysicalDeviceProperties2,
    pub(crate) features: VkPhysicalDeviceFeatures2,
    pub(crate) dynamic_rendering_features: VkPhysicalDeviceDynamicRenderingFeatures,
    pub(crate) descriptor_indexing_features: VkPhysicalDeviceDescriptorIndexingFeatures,

}

impl PhysicalDevice {

    pub fn from_handle(vk_vulkan: &VkVulkan, physical_device_handle: VkHandle,) -> Result<Self, VkError>  {

        let mut physical_device = PhysicalDevice {
            vk_handle: physical_device_handle,
            queue_families: Vec::default(),
            extension_properties: Vec::default(),
            memory_properties: VkPhysicalDeviceMemoryProperties::default(),
            properties: VkPhysicalDeviceProperties2::default(),
            features: VkPhysicalDeviceFeatures2::default(),
            dynamic_rendering_features: VkPhysicalDeviceDynamicRenderingFeatures::default(),
            descriptor_indexing_features: VkPhysicalDeviceDescriptorIndexingFeatures::default(),
        };

        physical_device.features.p_next = &mut physical_device.dynamic_rendering_features as *mut _ as *mut core::ffi::c_void;
        physical_device.dynamic_rendering_features.p_next = &mut physical_device.descriptor_indexing_features as *mut _ as *mut core::ffi::c_void;

        vk_vulkan.vk_vulkan_1_1.vk_get_physical_device_properties_2(&physical_device.vk_handle, &mut physical_device.properties,);
        vk_vulkan.vk_vulkan_1_1.vk_get_physical_device_features_2(&physical_device.vk_handle, &mut physical_device.features,);
        vk_vulkan.vk_vulkan_1_1.vk_get_physical_device_queue_family_properties_2(&physical_device.vk_handle, &mut physical_device.queue_families,);

        let result = vk_vulkan.vk_vulkan_1_0.vk_enumerate_device_extension_properties(&physical_device.vk_handle, &mut physical_device.extension_properties,);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        vk_vulkan.vk_vulkan_1_0.vk_get_physical_device_memory_properties(&physical_device.vk_handle,&mut physical_device.memory_properties,);

        Ok(physical_device)

    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    pub fn properties_2(&self) -> &VkPhysicalDeviceProperties2 {
        &self.properties
    }

    pub fn features_2(&self) -> &VkPhysicalDeviceFeatures2 {
        &self.features
    }

    pub fn properties(&self) -> &VkPhysicalDeviceProperties {
        &self.properties.properties
    }

    pub fn features(&self) -> &VkPhysicalDeviceFeatures {
        &self.features.features
    }


    pub fn memory_properties(&self) -> &VkPhysicalDeviceMemoryProperties {
        &self.memory_properties
    }

    pub fn find_memory_type(&self, type_filter: u32, properties: VkMemoryPropertyFlags) -> Result<u32, VkError> {

        for i in 0..self.memory_properties.memory_type_count {
            if (type_filter & (1 << i)) != 0
                && (self.memory_properties.memory_types[i as usize].property_flags & properties) == properties
            {
                return Ok(i);
            }
        }

        Err(VkError::DeviceNoSuitableMemoryType { type_filter, properties })

    }

}

//Support methods
impl PhysicalDevice {

    pub fn supports_extension(&self, extension_name: &CStr) -> bool {
        self.extension_properties
            .iter()
            .any(|prop| {
                let prop_name_cstr = unsafe { CStr::from_ptr(prop.extension_name.as_ptr()) };
                prop_name_cstr == extension_name
            })
    }

    pub fn support_sampler_anysotropy(&self) -> bool {
        self.features().sampler_anisotropy.as_bool()
    }

    pub fn support_dynamic_rendering_features(&self) -> bool {
        self.dynamic_rendering_features.dynamic_rendering.as_bool()
    }

    /// Vérifie que le GPU supporte l'ensemble des fonctionnalités "descriptor indexing" que
    /// `Device::new` active systématiquement à la création du device logique (bindless).
    pub fn support_descriptor_indexing_features(&self) -> bool {
        self.descriptor_indexing_features.runtime_descriptor_array.as_bool()
            && self.descriptor_indexing_features.descriptor_binding_partially_bound.as_bool()
            && self.descriptor_indexing_features.descriptor_binding_sampled_image_update_after_bind.as_bool()
            && self.descriptor_indexing_features.descriptor_binding_storage_buffer_update_after_bind.as_bool()
            && self.descriptor_indexing_features.shader_sampled_image_array_non_uniform_indexing.as_bool()
            && self.descriptor_indexing_features.descriptor_binding_variable_descriptor_count.as_bool()
    }

}

