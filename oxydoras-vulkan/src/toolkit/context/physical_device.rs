use std::ffi::CStr;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::RawInstance;
use crate::wrappers::physical_device::RawPhysicalDevice;

#[derive(Debug)]
pub struct PhysicalDevice {
    raw_physical_device: RawPhysicalDevice,
}

impl PhysicalDevice {
    pub fn new(instance: &RawInstance, physical_device_handle: VkHandle) -> Result<Self, VkError> {
        Ok(Self { raw_physical_device: RawPhysicalDevice::from_handle(instance, physical_device_handle)? })
    }

    pub fn raw_physical_device(&self) -> &RawPhysicalDevice {
        &self.raw_physical_device
    }

    pub fn find_memory_type(&self, type_filter: u32, properties: VkMemoryPropertyFlags) -> Result<u32, VkError> {
        let memory_properties = self.raw_physical_device.memory_properties();

        for i in 0..memory_properties.memory_type_count {
            if (type_filter & (1 << i)) != 0 && (memory_properties.memory_types[i as usize].property_flags & properties) == properties {
                return Ok(i);
            }
        }

        Err(VkError::DeviceNoSuitableMemoryType { type_filter, properties })
    }

    pub fn supports_extension(&self, extension_name: &CStr) -> bool {
        self.raw_physical_device.extension_properties().iter().any(|properties| properties.name() == extension_name)
    }

    pub fn support_sampler_anysotropy(&self) -> bool {
        self.raw_physical_device.features().sampler_anisotropy.as_bool()
    }

    pub fn support_dynamic_rendering_features(&self) -> bool {
        self.raw_physical_device.dynamic_rendering_features().dynamic_rendering.as_bool()
    }

    /// Vérifie que le GPU supporte toutes les options "descriptor indexing" que `Device` active avec
    /// `use_bindless_descriptor`.
    pub fn support_descriptor_indexing_features(&self) -> bool {
        let features = self.raw_physical_device.descriptor_indexing_features();

        features.runtime_descriptor_array.as_bool()
            && features.descriptor_binding_partially_bound.as_bool()
            && features.descriptor_binding_sampled_image_update_after_bind.as_bool()
            && features.descriptor_binding_storage_buffer_update_after_bind.as_bool()
            && features.shader_sampled_image_array_non_uniform_indexing.as_bool()
            && features.descriptor_binding_variable_descriptor_count.as_bool()
    }
}
