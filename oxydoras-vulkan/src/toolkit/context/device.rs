use std::sync::Arc;
use crate::binding::constants::extensions::extension::EXT_MEMORY_BUDGET_NAME;
use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_synchronization_2_features::VkPhysicalDeviceSynchronization2Features;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::physical_device::PhysicalDevice;
use crate::toolkit::context::queue::Queue;
use crate::wrappers::{RawAllocator, RawAllocatorDescription, RawDevice, RawDeviceDescription};

#[derive(Debug, Default, Clone, Copy)]
pub struct DeviceDescription<'a> {
    pub graphic_queue_family: u32,
    pub transfer_queue_family: u32,
    pub compute_queue_family: u32,
    pub present_queue_family: u32,

    /// Active les options Vulkan dont le bindless a besoin. Le GPU doit les proposer, voir
    /// `PhysicalDevice::supports_descriptor_indexing`.
    pub use_bindless_descriptor: bool,

    /// Active le dynamic rendering, dont `RawPipeline` a besoin. Le GPU doit le proposer, voir
    /// `PhysicalDevice::supports_dynamic_rendering`.
    pub use_dynamic_rendering: bool,

    /// Active la synchronisation de Vulkan 1.3, dont `vk_cmd_write_timestamp_2` a besoin. Le GPU doit la proposer, voir
    /// `PhysicalDevice::supports_synchronization2`.
    pub use_synchronization2: bool,

    /// Active l'anisotropie, dont `RawSamplerDescription::max_anisotropy` a besoin. Le GPU doit la proposer, voir
    /// `PhysicalDevice::supports_sampler_anisotropy`.
    pub use_sampler_anisotropy: bool,

    /// Permet à `CommandBuffer::draw_indexed_indirect` de lancer plusieurs dessins à la fois. Le GPU doit le proposer, voir
    /// `PhysicalDevice::supports_multi_draw_indirect`.
    pub use_multi_draw_indirect: bool,

    /// Permet un `first_instance` non nul dans un dessin indirect. Le GPU doit le proposer, voir
    /// `PhysicalDevice::supports_draw_indirect_first_instance`.
    pub use_draw_indirect_first_instance: bool,

    /// Avec `VK_EXT_memory_budget`, `RawAllocator::heap_budgets` demande la mémoire disponible au pilote, au lieu de l'estimer.
    pub extensions: &'a [VkName<'a>],
}

#[derive(Debug)]
pub struct Device {
    raw_device: Arc<RawDevice>,
    physical_device: PhysicalDevice,
    raw_allocator: Arc<RawAllocator>,

    graphic_queue: Queue,
    transfer_queue: Queue,
    present_queue: Queue,
    compute_queue: Queue,
}

impl Device {
    /// `DeviceSelector::select` donne un GPU et une description qui vont ensemble.
    pub fn new(physical_device: PhysicalDevice, device_description: &DeviceDescription) -> Result<Self, VkError> {
        // Vulkan refuserait aussi, mais sans dire ce qui manque.
        physical_device.check_support(device_description)?;

        let enabled_features = VkPhysicalDeviceFeatures {
            sampler_anisotropy: VkBool32::from_bool(device_description.use_sampler_anisotropy),
            multi_draw_indirect: VkBool32::from_bool(device_description.use_multi_draw_indirect),
            draw_indirect_first_instance: VkBool32::from_bool(device_description.use_draw_indirect_first_instance),
            ..Default::default()
        };

        let raw_device_description = RawDeviceDescription {
            enabled_extensions: device_description.extensions,
            enabled_features: &enabled_features,
            descriptor_indexing_features: Device::create_descriptor_indexing_features(device_description.use_bindless_descriptor),
            dynamic_rendering_features: Device::create_dynamic_rendering_features(device_description.use_dynamic_rendering),
            synchronization2_features: VkPhysicalDeviceSynchronization2Features::default().synchronization2(VkBool32::from_bool(device_description.use_synchronization2)),
            queue_families: &[device_description.graphic_queue_family, device_description.transfer_queue_family, device_description.compute_queue_family, device_description.present_queue_family],
        };

        let raw_device = Arc::new(RawDevice::new(physical_device.raw_physical_device(), raw_device_description)?);

        let raw_allocator_description = RawAllocatorDescription {
            use_memory_budget: device_description.extensions.iter().any(|extension| extension.as_c_str() == EXT_MEMORY_BUDGET_NAME),
        };

        let device = Device {
            graphic_queue: Queue::new(&raw_device, device_description.graphic_queue_family)?,
            transfer_queue: Queue::new(&raw_device, device_description.transfer_queue_family)?,
            present_queue: Queue::new(&raw_device, device_description.present_queue_family)?,
            compute_queue: Queue::new(&raw_device, device_description.compute_queue_family)?,
            raw_allocator: Arc::new(RawAllocator::new(&raw_device, &raw_allocator_description)?),
            physical_device,
            raw_device,
        };

        Ok(device)
    }

    pub fn raw(&self) -> &Arc<RawDevice> {
        &self.raw_device
    }

    pub fn physical_device(&self) -> &PhysicalDevice {
        &self.physical_device
    }

    pub fn graphic_queue(&self) -> &Queue {
        &self.graphic_queue
    }

    pub fn transfer_queue(&self) -> &Queue {
        &self.transfer_queue
    }

    pub fn present_queue(&self) -> &Queue {
        &self.present_queue
    }

    pub fn compute_queue(&self) -> &Queue {
        &self.compute_queue
    }

    /// L'allocateur que se partagent les buffers et les images de toolkit.
    pub fn raw_allocator(&self) -> &Arc<RawAllocator> {
        &self.raw_allocator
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
    }

    fn create_dynamic_rendering_features(use_dynamic_rendering: bool) -> VkPhysicalDeviceDynamicRenderingFeatures<'static> {
        let enabled = VkBool32::from_bool(use_dynamic_rendering);

        VkPhysicalDeviceDynamicRenderingFeatures::default().dynamic_rendering(enabled)
    }
}
