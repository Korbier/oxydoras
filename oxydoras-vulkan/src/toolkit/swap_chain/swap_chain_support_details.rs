use crate::binding::vk_extension::vk_khr_surface::vk_extension::{vk_get_physical_device_surface_capabilities_khr, vk_get_physical_device_surface_formats_khr, vk_get_physical_device_surface_present_modes_khr};
use crate::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::Instance;
use crate::wrappers::physical_device::PhysicalDevice;
use crate::wrappers::surface::Surface;

#[derive(Debug, Default)]
pub struct SwapChainSupportDetails {
    pub capabilities: VkSurfaceCapabilitiesKHR,
    pub formats: Vec<VkSurfaceFormatKHR>,
    pub present_modes: Vec<VkPresentModeKHR>,
}

impl SwapChainSupportDetails {

    pub fn new(vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_physical_device: &PhysicalDevice, vk_surface: &Surface) -> Result<Self, VkError> {

        let capabilities = SwapChainSupportDetails::get_capabilities(vk_vulkan, vk_instance, vk_physical_device, vk_surface)?;
        let formats = SwapChainSupportDetails::get_formats(vk_vulkan, vk_instance, vk_physical_device, vk_surface)?;
        let present_modes = SwapChainSupportDetails::get_present_modes(vk_vulkan, vk_instance, vk_physical_device, vk_surface)?;

        Ok(SwapChainSupportDetails{
            capabilities,
            formats,
            present_modes,
        })

    }

}

//Private
impl SwapChainSupportDetails {

    fn get_capabilities(vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_physical_device: &PhysicalDevice, vk_surface: &Surface) -> Result<VkSurfaceCapabilitiesKHR, VkError> {

        let mut surface_capabilities: VkSurfaceCapabilitiesKHR = VkSurfaceCapabilitiesKHR::default();

        let result = vk_get_physical_device_surface_capabilities_khr(
            vk_vulkan,
            &vk_instance.vk_handle,
            vk_physical_device.vk_handle,
            vk_surface.vk_handle,
            &mut surface_capabilities,
        );

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(surface_capabilities)

    }

    fn get_formats(vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_physical_device: &PhysicalDevice, vk_surface: &Surface) -> Result<Vec<VkSurfaceFormatKHR>, VkError> {

        let mut surface_formats = Vec::default();

        let result = vk_get_physical_device_surface_formats_khr(vk_vulkan, vk_instance.vk_handle, vk_physical_device.vk_handle, vk_surface.vk_handle, &mut surface_formats,);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(surface_formats)

    }

    fn get_present_modes(vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_physical_device: &PhysicalDevice, vk_surface: &Surface) -> Result<Vec<VkPresentModeKHR>, VkError> {

        let mut present_modes = Vec::default();

        let result = vk_get_physical_device_surface_present_modes_khr(vk_vulkan, vk_instance.vk_handle, vk_physical_device.vk_handle, vk_surface.vk_handle, &mut present_modes,);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(present_modes)

    }
}