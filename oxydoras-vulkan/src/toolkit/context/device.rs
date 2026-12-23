pub struct DeviceExtensions {

}

pub struct DeviceFeatures {
    pub runtime_descriptor_array: bool,
    pub descriptor_binding_partially_bound: bool,
    pub descriptor_binding_sampled_image_update_after_bind: bool,
    pub descriptor_binding_storage_buffer_update_after_bind: bool,
    pub shader_sampled_image_array_non_uniform_indexing: bool,
    pub descriptor_binding_variable_descriptor_count: bool,
}

pub struct DeviceDescription {
    
    pub graphic_queue_indice: u32,
    pub transfer_queue_indice: u32,
    pub compute_queue_indice: u32,
    pub present_queue_indice: u32,

    pub use_bindless_descriptor: bool,

    pub extensions: DeviceExtensions,
    pub features: DeviceFeatures

}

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
        
        let enabled_features = Device::create_enabled_features(device_description);
        let enabled_extensions = Device::create_enabled_extensions(device_description);

        let raw_device_description = Device::create_raw_device_description(device_description, enabled_features, enabled_extensions);

        let raw_device = RawDevice::new(vk_vulkan, &raw_physical_device, &raw_device_description);
        
        let device : Device = {
            raw_graphic_queue: RawQueue::new(vk_vulkan, &raw_device, device_description.graphic_queue_indice)?,
            raw_transfer_queue: RawQueue::new(vk_vulkan, &raw_device, device_description.transfer_queue_indice)?,
            raw_present_queue: RawQueue::new(vk_vulkan, &raw_device, device_description.present_queue_indice)?,
            raw_compute_queue: RawQueue::new(vk_vulkan, &raw_device, device_description.compute_queue_indice)?,
            raw_physical_device, 
            raw_device
        }

        Ok(device)

    }

    pub fn raw(&self) -> &RawDevice {
        &self.raw_device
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

pub impl Device {

    fn create_enabled_features(device_description: &DeviceDescription) -> VkPhysicalDeviceFeatures {
        let mut enabled_features = VkPhysicalDeviceFeatures::default();
        enabled_features.runtime_descriptor_array(device_description.features.runtime_descriptor_array as VkBool32);
        enabled_features.descriptor_binding_partially_bound(device_description.features.descriptor_binding_partially_bound as VkBool32);
        enabled_features.descriptor_binding_sampled_image_update_after_bind(device_description.features.descriptor_binding_sampled_image_update_after_bind as VkBool32);
        enabled_features.descriptor_binding_storage_buffer_update_after_bind(device_description.features.descriptor_binding_storage_buffer_update_after_bind as VkBool32);
        enabled_features.shader_sampled_image_array_non_uniform_indexing(device_description.features.shader_sampled_image_array_non_uniform_indexing as VkBool32);
        enabled_features.descriptor_binding_variable_descriptor_count(device_description.features.descriptor_binding_variable_descriptor_count as VkBool32);
        enabled_features
    }

    fn create_enabled_extensions(device_description: &DeviceDescription) -> Vec<VkName> {
        let mut enabled_extensions: Vec<VkName> = Vec::new();
        // Set the extensions based on device_description.extensions
        enabled_extensions
    }

    fn create_raw_device_description(device_description: &DeviceDescriptionenabled_features: VkPhysicalDeviceFeatures, enabled_extensions: Vec<VkName>) -> RawDeviceDescription {
        RawDeviceDescription {
            enabled_extensions: &enabled_extensions,
            enabled_features: &enabled_features,
            graphic_queue_indice: device_description.graphic_queue_indice,
            transfer_queue_indice: device_description.transfer_queue_indice,
            compute_queue_indice: device_description.compute_queue_indice,
            present_queue_indice: device_description.present_queue_indice,
        }
    }

}
