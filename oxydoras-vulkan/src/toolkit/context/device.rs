use std::sync::Arc;
use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::{RawDevice, RawDeviceDescription};
use crate::wrappers::instance::RawInstance;
use crate::wrappers::physical_device::RawPhysicalDevice;
use crate::wrappers::queue::RawQueue;

#[derive(Debug, Default, Clone, Copy)]
pub struct DeviceDescription<'a> {
    pub graphic_queue_indice: u32,
    pub transfer_queue_indice: u32,
    pub compute_queue_indice: u32,
    pub present_queue_indice: u32,

    /// Active les options Vulkan dont le bindless a besoin. Le GPU doit les proposer, voir
    /// `RawPhysicalDevice::support_descriptor_indexing_features`.
    pub use_bindless_descriptor: bool,

    /// Active le dynamic rendering, dont `RawPipeline` a besoin. Le GPU doit le proposer, voir
    /// `RawPhysicalDevice::support_dynamic_rendering_features`.
    pub use_dynamic_rendering: bool,

    pub extensions: &'a [VkName<'a>],
}

#[derive(Debug)]
pub struct Device {
    raw_device: Arc<RawDevice>,
    raw_physical_device: RawPhysicalDevice,

    pub(crate) raw_graphic_queue: RawQueue,
    pub(crate) raw_transfer_queue: RawQueue,
    pub(crate) raw_present_queue: RawQueue,
    pub(crate) raw_compute_queue: RawQueue,
}

impl Device {
    pub fn new(instance: &Arc<RawInstance>, raw_physical_device: RawPhysicalDevice, device_description: &DeviceDescription) -> Result<Self, VkError> {
        let enabled_features = VkPhysicalDeviceFeatures::default();

        let raw_device_description = RawDeviceDescription {
            enabled_extensions: device_description.extensions,
            enabled_features: &enabled_features,
            descriptor_indexing_features: Device::create_descriptor_indexing_features(device_description.use_bindless_descriptor),
            dynamic_rendering_features: Device::create_dynamic_rendering_features(device_description.use_dynamic_rendering),
            graphic_queue_indice: device_description.graphic_queue_indice,
            transfer_queue_indice: device_description.transfer_queue_indice,
            compute_queue_indice: device_description.compute_queue_indice,
            present_queue_indice: device_description.present_queue_indice,
        };

        let raw_device = Arc::new(RawDevice::new(instance, &raw_physical_device, raw_device_description)?);

        let device = Device {
            raw_graphic_queue: RawQueue::new(raw_device.vulkan(), &raw_device, device_description.graphic_queue_indice)?,
            raw_transfer_queue: RawQueue::new(raw_device.vulkan(), &raw_device, device_description.transfer_queue_indice)?,
            raw_present_queue: RawQueue::new(raw_device.vulkan(), &raw_device, device_description.present_queue_indice)?,
            raw_compute_queue: RawQueue::new(raw_device.vulkan(), &raw_device, device_description.compute_queue_indice)?,
            raw_physical_device,
            raw_device,
        };

        Ok(device)
    }

    pub fn raw(&self) -> &Arc<RawDevice> {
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
    fn create_descriptor_indexing_features(use_bindless_descriptor: bool) -> VkPhysicalDeviceDescriptorIndexingFeatures<'static> {
        let enabled = VkBool32::from_bool(use_bindless_descriptor);

        VkPhysicalDeviceDescriptorIndexingFeatures::default()
            .runtime_descriptor_array(enabled)
            .descriptor_binding_partially_bound(enabled)
            .descriptor_binding_sampled_image_update_after_bind(enabled)
            .descriptor_binding_storage_buffer_update_after_bind(enabled)
            .shader_sampled_image_array_non_uniform_indexing(enabled)
            .descriptor_binding_variable_descriptor_count(enabled)
    }

    fn create_dynamic_rendering_features(use_dynamic_rendering: bool) -> VkPhysicalDeviceDynamicRenderingFeatures<'static> {
        let enabled = VkBool32::from_bool(use_dynamic_rendering);

        VkPhysicalDeviceDynamicRenderingFeatures::default().dynamic_rendering(enabled)
    }
}
