pub mod device;
pub mod device_selector;
pub mod physical_device;
pub mod queue;

use std::ffi::CStr;
use std::sync::Arc;
use crate::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use crate::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use crate::binding::constants::versions::VK_VERSION_1_3;
use crate::binding::make_api_version;
use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan::VkVulkan;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::{Device, DeviceDescription};
use crate::toolkit::context::device_selector::DeviceSelector;
use crate::wrappers::{RawDebugger, RawDebuggerDescription, RawInstance, RawInstanceDescription, RawSurface};

#[derive(Debug, Default, Clone, Copy)]
pub struct ContextDescription<'a> {
    pub application_name: &'a CStr,
    pub application_version: u32,

    /// L'extension d'instance qui crée la surface, par exemple `VK_KHR_win32_surface`. `Context` ajoute `VK_KHR_surface`.
    pub surface_extensions: &'a [VkName<'a>],

    /// Ce que le moteur demande au GPU. Les familles de queues sont ignorées : `DeviceSelector` les choisit. `Context` ajoute
    /// `VK_KHR_swapchain`.
    pub device: DeviceDescription<'a>,

    /// Pendant le développement, `Some(RawDebuggerDescription::default())` active les validation layers et envoie leurs
    /// messages à `tracing`. Il leur faut le SDK Vulkan : laisser `None` dans un programme distribué, sinon il ne démarre que
    /// sur les PC qui l'ont.
    pub debugger: Option<RawDebuggerDescription>,
}

/// Ce que le moteur crée une seule fois, au démarrage : l'instance, la surface de la fenêtre et le device.
///
/// Le swapchain n'en fait pas partie : il change avec la fenêtre, et appartient à celui qui dessine. Comme tous les objets, il
/// garde en vie ce dont il dépend, donc l'ordre de destruction n'a pas d'importance.
#[derive(Debug)]
pub struct Context {
    // Détruits dans cet ordre : le debugger, après le device et la surface, voit aussi leur destruction.
    device: Device,
    surface: Arc<RawSurface>,
    debugger: Option<RawDebugger>,
    instance: Arc<RawInstance>,
}

impl Context {
    /// `create_surface` crée la surface de la fenêtre avec l'instance qu'elle reçoit : toolkit n'a pas à connaître la fenêtre. La
    /// fenêtre doit rester ouverte tant que la surface existe.
    pub fn new<F>(vk_vulkan: &VkVulkan, description: &ContextDescription, create_surface: F) -> Result<Self, VkError>
    where
        F: FnOnce(&Arc<RawInstance>) -> Result<RawSurface, VkError>,
    {
        let instance = Arc::new(Context::create_instance(vk_vulkan, description)?);
        // Juste après l'instance, pour recevoir les messages de tout ce qui suit.
        let debugger = description.debugger.as_ref().map(|debugger| RawDebugger::new(&instance, debugger)).transpose()?;
        let surface = Arc::new(create_surface(&instance)?);

        let extensions = Context::with_extension(description.device.extensions, KHR_SWAPCHAIN_EXTENSION_NAME);
        let requested = DeviceDescription { extensions: &extensions, ..description.device };
        let (physical_device, device_description) = DeviceSelector::select(&instance, Some(&surface), &requested)?;
        let device = Device::new(physical_device, &device_description)?;

        Ok(Self { device, surface, debugger, instance })
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    /// À donner à `SwapChain::new`.
    pub fn surface(&self) -> &Arc<RawSurface> {
        &self.surface
    }

    pub fn raw_instance(&self) -> &Arc<RawInstance> {
        &self.instance
    }

    pub fn raw_debugger(&self) -> Option<&RawDebugger> {
        self.debugger.as_ref()
    }
}

impl Context {
    fn create_instance(vk_vulkan: &VkVulkan, description: &ContextDescription) -> Result<RawInstance, VkError> {
        let mut enabled_extension = Context::with_extension(description.surface_extensions, KHR_SURFACE_NAME);
        let mut enabled_layers = Vec::new();
        if description.debugger.is_some() {
            enabled_extension = Context::with_extension(&enabled_extension, EXT_DEBUG_UTILS_NAME);
            enabled_layers.push(VkName::new(LAYER_KHRONOS_VALIDATION_NAME));
        }

        let instance_description = RawInstanceDescription {
            enabled_extension,
            enabled_layers,
            application_name: description.application_name,
            application_version: description.application_version,
            engine_name: c"oxydoras",
            engine_version: make_api_version(0, 0, 1, 0),
            api_version: VK_VERSION_1_3,
            debugger: description.debugger,
        };
        RawInstance::new(vk_vulkan, &instance_description)
    }

    /// Ajoute une extension, sauf si l'appelant l'a déjà demandée.
    fn with_extension<'a>(extensions: &[VkName<'a>], added: &'static CStr) -> Vec<VkName<'a>> {
        let mut extensions = extensions.to_vec();
        if !extensions.iter().any(|extension| extension.as_c_str() == added) {
            extensions.push(VkName::new(added));
        }
        extensions
    }
}
