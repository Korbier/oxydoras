//! Un device de toolkit surveillé par les validation layers, avec une surface sans fenêtre au besoin.

use std::sync::Arc;

use oxydoras_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::device_selector::DeviceSelector;
use oxydoras_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_vulkan::wrappers::{RawFence, RawFenceDescription, RawInstance, RawInstanceDescription, RawSurface};

use super::validation::Messages;
use super::{EXT_HEADLESS_SURFACE_NAME, charger_vulkan, creer_surface_sans_fenetre, extension_disponible};

pub struct ContexteToolkit {
    // Détruits dans cet ordre : `surveillance`, en dernier, voit aussi les objets oubliés.
    pub surface: Option<Arc<RawSurface>>,
    pub device: Device,
    pub famille: u32,
    pub instance: Arc<RawInstance>,
    surveillance: Surveillance,
}

impl ContexteToolkit {
    pub fn new() -> Result<Self, VkError> {
        Self::avec_options(&DeviceDescription::default())
    }

    /// Avec des options en plus. Le dynamic rendering est toujours activé.
    pub fn avec_options(options: &DeviceDescription) -> Result<Self, VkError> {
        Self::creer(&charger_vulkan(), false, options)
    }

    /// `surface` vaut `None` si le pilote ne propose pas `VK_EXT_headless_surface`.
    pub fn avec_surface() -> Result<Self, VkError> {
        let vulkan = charger_vulkan();
        let disponible = extension_disponible(&vulkan, EXT_HEADLESS_SURFACE_NAME);
        Self::creer(&vulkan, disponible, &DeviceDescription::default())
    }

    fn creer(vulkan: &VkVulkan, avec_surface: bool, options: &DeviceDescription) -> Result<Self, VkError> {
        let mut extensions = vec![VkName::new(EXT_DEBUG_UTILS_NAME)];
        if avec_surface {
            extensions.extend([VkName::new(KHR_SURFACE_NAME), VkName::new(EXT_HEADLESS_SURFACE_NAME)]);
        }
        let description = RawInstanceDescription {
            enabled_extension: extensions,
            enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
            application_name: c"tests de toolkit",
            application_version: 1,
            engine_name: c"oxydoras",
            engine_version: 1,
            api_version: VK_VERSION_1_3,
            debugger: None,
        };
        let instance = Arc::new(RawInstance::new(vulkan, &description)?);
        let surveillance = Surveillance { messages: Messages::ecouter(instance.vulkan(), &instance.handle()), instance: Arc::clone(&instance) };

        // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
        let surface = if avec_surface {
            Some(Arc::new(unsafe { RawSurface::from_handle(&instance, creer_surface_sans_fenetre(instance.vulkan(), &instance.handle())) }?))
        } else {
            None
        };

        let extensions: &[VkName] = if avec_surface { &[VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)] } else { &[] };
        let (physical_device, description) = DeviceSelector::select(&instance, surface.as_deref(), &DeviceDescription { extensions, use_dynamic_rendering: true, ..*options })?;
        let device = Device::new(physical_device, &description)?;

        Ok(Self { surface, device, famille: description.graphic_queue_family, instance, surveillance })
    }

    /// Enregistre des commandes, les envoie au GPU et attend qu'il ait fini.
    pub fn executer(&self, enregistrer: impl FnOnce(&CommandBuffer) -> Result<(), VkError>) -> Result<(), VkError> {
        let commandes = CommandPool::new(&self.device, &CommandPoolDescription::new(self.famille))?.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
        commandes.begin()?;
        enregistrer(&commandes)?;
        commandes.end()?;

        let terminee = RawFence::new(self.device.raw(), &RawFenceDescription::default())?;
        self.device.graphic_queue().submit(&SubmitDescription { command_buffers: &[&commandes], ..Default::default() }, Some(&terminee))?;
        assert!(terminee.wait_for(u64::MAX)?);
        Ok(())
    }
}

/// À la fin du test, échoue si les validation layers ont signalé quelque chose.
struct Surveillance {
    messages: Messages,
    instance: Arc<RawInstance>,
}

impl Drop for Surveillance {
    fn drop(&mut self) {
        self.messages.arreter(self.instance.vulkan(), &self.instance.handle());

        // Paniquer pendant une panique arrêterait tout le programme, sans message.
        let messages = self.messages.prendre();
        if !std::thread::panicking() {
            assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
        }
    }
}
