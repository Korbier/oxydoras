use crate::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::physical_device::PhysicalDevice;
use crate::wrappers::surface::RawSurface;

/// Ce que la surface accepte avec ce GPU. À relire après un changement de taille de la fenêtre.
#[derive(Debug, Default)]
pub struct SwapChainSupportDetails {
    pub capabilities: VkSurfaceCapabilitiesKHR,
    pub formats: Vec<VkSurfaceFormatKHR>,
    pub present_modes: Vec<VkPresentModeKHR>,
}

impl SwapChainSupportDetails {
    pub fn new(physical_device: &PhysicalDevice, surface: &RawSurface) -> Result<Self, VkError> {
        let khr_surface = surface.instance().vulkan().khr_surface()?;
        let physical_device_handle = physical_device.raw_physical_device().handle();

        let mut capabilities = VkSurfaceCapabilitiesKHR::default();
        khr_surface.vk_get_physical_device_surface_capabilities_khr(&physical_device_handle, surface.handle(), &mut capabilities).into_result()?;

        Ok(Self {
            capabilities,
            formats: khr_surface.vk_get_physical_device_surface_formats_khr(&physical_device_handle, surface.handle())?,
            present_modes: khr_surface.vk_get_physical_device_surface_present_modes_khr(&physical_device_handle, surface.handle())?,
        })
    }
}
