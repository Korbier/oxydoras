use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use std::collections::HashSet;
use std::ffi::c_char;
use std::fmt::{Debug};
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use crate::errors::vk_error::VkError;
use crate::wrappers::physical_device::PhysicalDevice;

/// Priorités des queues : `static` pour que le pointeur reste valide jusqu'à `vkCreateDevice`.
static QUEUE_PRIORITIES: [f32; 1] = [1.0];

#[derive(Debug, Clone, Copy)]
pub struct DeviceDescription<'a> {
    pub enabled_extensions: &'a [*const c_char],
    pub enabled_features: &'a VkPhysicalDeviceFeatures,
    pub graphic_queue_indice: u32,
    pub transfer_queue_indice: u32,
    pub compute_queue_indice: u32,
    pub present_queue_indice: u32,
}

#[derive(Debug, Default)]
pub struct Device {
    pub(crate) vk_handle: VkHandle,
    pub(crate) vk_graphic_queue: VkHandle,
    pub(crate) vk_transfer_queue: VkHandle,
    pub(crate) vk_present_queue: VkHandle,
    pub(crate) vk_compute_queue: VkHandle,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
///
/// destroy(...)
///     Releases the Vulkan resource.
impl Device {

    pub fn new(vk_vulkan: &VkVulkan, physical_device: &PhysicalDevice, device_description: &DeviceDescription,) -> Result<Self, VkError> {

        let mut device_indices: HashSet<u32> = HashSet::new();
        device_indices.insert(device_description.graphic_queue_indice);
        device_indices.insert(device_description.transfer_queue_indice);
        device_indices.insert(device_description.present_queue_indice);
        device_indices.insert(device_description.compute_queue_indice);

        let mut device_queue_create_info: Vec<VkDeviceQueueCreateInfo> = Vec::new();

        for index in device_indices.iter() {
            device_queue_create_info.push(Device::create_queue_create_info(*index as _));
        }

        let mut device_create_info = VkDeviceCreateInfo {
            queue_create_info_count: device_queue_create_info.len() as _,
            p_queue_create_infos: device_queue_create_info.as_ptr(),
            enabled_extension_count: device_description.enabled_extensions.len() as _,
            pp_enabled_extension_names: device_description.enabled_extensions.as_ptr(),
            p_enabled_features: device_description.enabled_features,
            ..Default::default()
        };

        let mut descriptor_indexing_features = VkPhysicalDeviceDescriptorIndexingFeatures {
            runtime_descriptor_array: VkBool32::VK_TRUE,
            descriptor_binding_partially_bound: VkBool32::VK_TRUE,
            descriptor_binding_sampled_image_update_after_bind: VkBool32::VK_TRUE,
            descriptor_binding_storage_buffer_update_after_bind: VkBool32::VK_TRUE,
            shader_sampled_image_array_non_uniform_indexing: VkBool32::VK_TRUE,
            descriptor_binding_variable_descriptor_count: VkBool32::VK_TRUE,
            ..Default::default()
        };
        // Keep both feature structs alive through vkCreateDevice while chaining
        // descriptor indexing after dynamic rendering.
        let dynamic_rendering_features = VkPhysicalDeviceDynamicRenderingFeatures {
            p_next: &mut descriptor_indexing_features as *mut _ as *mut core::ffi::c_void,
            ..VkPhysicalDeviceDynamicRenderingFeatures::enabled()
        };
        device_create_info.p_next = &dynamic_rendering_features as *const _ as *const core::ffi::c_void;

        let mut vk_device = Device::default();

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_device(&physical_device.vk_handle, &device_create_info, &mut vk_device.vk_handle,);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        vk_vulkan.vk_vulkan_1_0.vk_get_device_queue(&vk_device.vk_handle, device_description.graphic_queue_indice, 0, &mut vk_device.vk_graphic_queue,);
        vk_vulkan.vk_vulkan_1_0.vk_get_device_queue(&vk_device.vk_handle, device_description.transfer_queue_indice, 0, &mut vk_device.vk_transfer_queue,);
        vk_vulkan.vk_vulkan_1_0.vk_get_device_queue(&vk_device.vk_handle, device_description.present_queue_indice, 0, &mut vk_device.vk_present_queue,);
        vk_vulkan.vk_vulkan_1_0.vk_get_device_queue(&vk_device.vk_handle, device_description.compute_queue_indice, 0, &mut vk_device.vk_compute_queue,);

        Ok(vk_device)

    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan) {
        vk_vulkan.vk_vulkan_1_0.vk_destroy_device(&self.vk_handle);
    }

}

impl Device {

    pub fn graphic_queue(&self) -> VkHandle {
        self.vk_graphic_queue
    }

    pub fn transfer_queue(&self) -> VkHandle {
        self.vk_transfer_queue
    }

    pub fn present_queue(&self) -> VkHandle {
        self.vk_present_queue
    }

    pub fn compute_queue(&self) -> VkHandle {
        self.vk_compute_queue
    }

    pub fn wait_idle(&self, vk_vulkan: &VkVulkan) -> Result<(), VkError> {
        vk_vulkan.vk_vulkan_1_0.vk_device_wait_idle(&self.vk_handle).into_result()
    }

    pub fn queue_wait_idle(&self, vk_vulkan: &VkVulkan, queue: &VkHandle) -> Result<(), VkError> {
        vk_vulkan.vk_vulkan_1_0.vk_queue_wait_idle(queue).into_result()
    }
}

impl Device {

    fn create_queue_create_info(family_index: u32) -> VkDeviceQueueCreateInfo {

        VkDeviceQueueCreateInfo::default()
            .queue_family_index(family_index)
            .queue_count(QUEUE_PRIORITIES.len() as u32)
            .p_queue_priorities(QUEUE_PRIORITIES.as_ptr())

    }

}