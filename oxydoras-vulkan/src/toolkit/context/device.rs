use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::{RawDevice, RawDeviceDescription};
use crate::wrappers::physical_device::RawPhysicalDevice;
use crate::wrappers::queue::RawQueue;

#[derive(Debug, Default, Clone, Copy)]
pub struct DeviceExtensions {}

#[derive(Debug, Default, Clone, Copy)]
pub struct DeviceFeatures {
    pub runtime_descriptor_array: bool,
    pub descriptor_binding_partially_bound: bool,
    pub descriptor_binding_sampled_image_update_after_bind: bool,
    pub descriptor_binding_storage_buffer_update_after_bind: bool,
    pub shader_sampled_image_array_non_uniform_indexing: bool,
    pub descriptor_binding_variable_descriptor_count: bool,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DeviceDescription {
    pub graphic_queue_indice: u32,
    pub transfer_queue_indice: u32,
    pub compute_queue_indice: u32,
    pub present_queue_indice: u32,

    /// Active les six options de `DeviceFeatures` d'un coup.
    pub use_bindless_descriptor: bool,

    pub extensions: DeviceExtensions,
    pub features: DeviceFeatures,
}

#[derive(Debug)]
pub struct Device {
    raw_device: RawDevice,
    raw_physical_device: RawPhysicalDevice,

    pub(crate) raw_graphic_queue: RawQueue,
    pub(crate) raw_transfer_queue: RawQueue,
    pub(crate) raw_present_queue: RawQueue,
    pub(crate) raw_compute_queue: RawQueue,
}

impl Device {
    pub fn new(vk_vulkan: &VkVulkan, raw_physical_device: RawPhysicalDevice, device_description: &DeviceDescription) -> Result<Self, VkError> {
        let enabled_features = VkPhysicalDeviceFeatures::default();
        let enabled_extensions = Device::create_enabled_extensions(device_description);

        let raw_device_description = RawDeviceDescription {
            enabled_extensions: &enabled_extensions,
            enabled_features: &enabled_features,
            descriptor_indexing_features: Device::create_descriptor_indexing_features(device_description),
            graphic_queue_indice: device_description.graphic_queue_indice,
            transfer_queue_indice: device_description.transfer_queue_indice,
            compute_queue_indice: device_description.compute_queue_indice,
            present_queue_indice: device_description.present_queue_indice,
        };

        let raw_device = RawDevice::new(vk_vulkan, &raw_physical_device, raw_device_description)?;

        let device = Device {
            raw_graphic_queue: RawQueue::new(vk_vulkan, &raw_device, device_description.graphic_queue_indice)?,
            raw_transfer_queue: RawQueue::new(vk_vulkan, &raw_device, device_description.transfer_queue_indice)?,
            raw_present_queue: RawQueue::new(vk_vulkan, &raw_device, device_description.present_queue_indice)?,
            raw_compute_queue: RawQueue::new(vk_vulkan, &raw_device, device_description.compute_queue_indice)?,
            raw_physical_device,
            raw_device,
        };

        Ok(device)
    }

    pub fn raw(&self) -> &RawDevice {
        &self.raw_device
    }

    pub fn raw_physical_device(&self) -> &RawPhysicalDevice {
        &self.raw_physical_device
    }

    pub fn raw_graphic_queue(&self) -> &RawQueue {
        &self.raw_graphic_queue
    }

    pub fn raw_transfer_queue(&self) -> &RawQueue {
        &self.raw_transfer_queue
    }

    pub fn raw_present_queue(&self) -> &RawQueue {
        &self.raw_present_queue
    }

    pub fn raw_compute_queue(&self) -> &RawQueue {
        &self.raw_compute_queue
    }
}

impl Device {
    fn create_descriptor_indexing_features(device_description: &DeviceDescription) -> VkPhysicalDeviceDescriptorIndexingFeatures<'static> {
        let features = &device_description.features;
        let enabled = |feature: bool| VkBool32::from_bool(device_description.use_bindless_descriptor || feature);

        VkPhysicalDeviceDescriptorIndexingFeatures::default()
            .runtime_descriptor_array(enabled(features.runtime_descriptor_array))
            .descriptor_binding_partially_bound(enabled(features.descriptor_binding_partially_bound))
            .descriptor_binding_sampled_image_update_after_bind(enabled(features.descriptor_binding_sampled_image_update_after_bind))
            .descriptor_binding_storage_buffer_update_after_bind(enabled(features.descriptor_binding_storage_buffer_update_after_bind))
            .shader_sampled_image_array_non_uniform_indexing(enabled(features.shader_sampled_image_array_non_uniform_indexing))
            .descriptor_binding_variable_descriptor_count(enabled(features.descriptor_binding_variable_descriptor_count))
    }

    fn create_enabled_extensions(_device_description: &DeviceDescription) -> Vec<VkName<'static>> {
        // Set the extensions based on device_description.extensions
        Vec::new()
    }
}
