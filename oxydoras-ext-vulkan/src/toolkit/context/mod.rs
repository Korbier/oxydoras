pub mod device;
pub mod device_selector;
pub mod instance;
pub mod physical_device;
pub mod queue;
pub mod surface;

use std::ffi::CStr;
use crate::binding::constants::extensions::extension::{KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan::VkVulkan;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::{Device, DeviceDescription};
use crate::toolkit::context::device_selector::DeviceSelector;
use crate::toolkit::context::instance::{DebuggerDescription, Instance, InstanceDescription, with_extension};
use crate::toolkit::context::surface::Surface;

#[derive(Debug, Default, Clone, Copy)]
pub struct ContextDescription<'a> {
    pub application_name: &'a CStr,
    pub application_version: u32,

    /// L'extension d'instance qui crée la surface, par exemple `VK_KHR_win32_surface`. `Context` ajoute `VK_KHR_surface`.
    pub surface_extensions: &'a [VkName<'a>],

    /// Ce que le moteur demande au GPU. Les familles de queues sont ignorées : `DeviceSelector` les choisit. `Context` ajoute
    /// `VK_KHR_swapchain`.
    pub device: DeviceDescription<'a>,

    /// Pour le développement seulement : voir `InstanceDescription::debugger`.
    pub debugger: Option<DebuggerDescription>,
}

/// Ce que le moteur crée une seule fois, au démarrage : l'instance, la surface de la fenêtre et le device.
///
/// Le swapchain n'en fait pas partie : il change avec la fenêtre, et appartient à celui qui dessine. Comme tous les objets, il
/// garde en vie ce dont il dépend, donc l'ordre de destruction n'a pas d'importance.
#[derive(Debug)]
pub struct Context {
    // Détruits dans cet ordre : le debugger de l'instance voit aussi la destruction du device et de la surface.
    device: Device,
    surface: Surface,
    instance: Instance,
}

impl Context {
    /// `create_surface` crée la surface de la fenêtre avec l'instance qu'elle reçoit : toolkit n'a pas à connaître la fenêtre. La
    /// fenêtre doit rester ouverte tant que la surface existe.
    pub fn new<F>(vk_vulkan: &VkVulkan, description: &ContextDescription, create_surface: F) -> Result<Self, VkError>
    where
        F: FnOnce(&Instance) -> Result<Surface, VkError>,
    {
        let instance_description = InstanceDescription {
            application_name: description.application_name,
            application_version: description.application_version,
            extensions: &with_extension(description.surface_extensions, KHR_SURFACE_NAME),
            debugger: description.debugger,
        };
        let instance = Instance::new(vk_vulkan, &instance_description)?;
        let surface = create_surface(&instance)?;

        let extensions = with_extension(description.device.extensions, KHR_SWAPCHAIN_EXTENSION_NAME);
        let requested = DeviceDescription { extensions: &extensions, ..description.device };
        let (physical_device, device_description) = DeviceSelector::select(&instance, Some(&surface), &requested)?;
        let device = Device::new(physical_device, &device_description)?;

        Ok(Self { device, surface, instance })
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    /// À donner à `SwapChain::new`.
    pub fn surface(&self) -> &Surface {
        &self.surface
    }

    pub fn instance(&self) -> &Instance {
        &self.instance
    }
}
