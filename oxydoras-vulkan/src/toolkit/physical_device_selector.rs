use crate::binding::constants::extensions::extension::KHR_SWAPCHAIN_EXTENSION_NAME;
use crate::binding::vk_extension::vk_khr_surface::vk_extension::vk_get_physical_device_surface_support_khr;
use crate::binding::vk_vulkan::VkVulkan;
use crate::errors::vk_error::VkError;
use crate::engine::device_selection::physical_device_selection::PhysicalDeviceSelection;
use crate::engine::device_selection::queue_indices::QueueIndices;
use crate::wrappers::instance::Instance;
use crate::wrappers::physical_device::PhysicalDevice;
use crate::wrappers::surface::Surface;

pub struct PhysicalDeviceSelector;

impl PhysicalDeviceSelector {

    pub fn select(vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_surface: &Surface,) -> Result<PhysicalDeviceSelection, VkError> {

        let handles = vk_instance.enumerate_physical_devices(vk_vulkan)?;

        for handle in handles {

            let physical_device = PhysicalDevice::from_handle(vk_vulkan, handle,)?;

            let queue_indices = Self::find_queue_indices(vk_vulkan, vk_surface, &vk_instance, &physical_device,)?;

            if !physical_device.supports_extension(KHR_SWAPCHAIN_EXTENSION_NAME,) {
                continue;
            }

            if !physical_device.support_sampler_anysotropy() {
                Err(VkError::PhysicalDeviceFeatureNotSupported { feature: "Sampler Anisotropy".to_string() })?;
                continue;
            }

            if !physical_device.support_dynamic_rendering_features() {
                Err(VkError::PhysicalDeviceFeatureNotSupported { feature: "Dynamic Rendering".to_string() })?;
                continue;
            }

            if !physical_device.support_descriptor_indexing_features() {
                Err(VkError::PhysicalDeviceFeatureNotSupported { feature: "Descriptor Indexing (bindless)".to_string() })?;
                continue;
            }

            return Ok(
                PhysicalDeviceSelection {
                    physical_device,
                    queue_indices,
                }
            );
        }

        Err(VkError::DeviceNotFound)

    }

}

//Private
impl PhysicalDeviceSelector {

    fn find_queue_indices(vk_vulkan: &VkVulkan, vk_surface: &Surface, vk_instance: &Instance, physical_device: &PhysicalDevice,) -> Result<QueueIndices, VkError> {

        let mut graphics = None;
        let mut compute = None;
        let mut transfer = None;
        let mut present = None;

        for (index, family) in physical_device.queue_families.iter().enumerate() {

            if graphics.is_none() && family.properties.queue_flags.is_graphics() {
                graphics = Some(index as u32);
            }

            if compute.is_none() && family.properties.queue_flags.is_compute() {
                compute = Some(index as u32);
            }

            if transfer.is_none() && family.properties.queue_flags.is_transfer(){
                transfer = Some(index as u32);
            }

            let mut supported = 0;

            unsafe {
                vk_get_physical_device_surface_support_khr(
                    vk_vulkan,
                    vk_instance.vk_handle,
                    physical_device.handle(),
                    index as u32,
                    vk_surface.handle(),
                    &mut supported,
                );
            }

            if present.is_none() && supported == 1 {
                present = Some(index as u32);
            }

        }

        Ok(
            QueueIndices {
                graphics_family: graphics.ok_or(VkError::DeviceGraphicQueueNotSupported)?,
                compute_family: compute.ok_or(VkError::DeviceComputeQueueNotSupported)?,
                transfer_family: transfer.ok_or(VkError::DeviceTransferQueueNotSupported)?,
                present_family: present.ok_or(VkError::DevicePresentQueueNotSupported)?,
            }
        )

    }

}