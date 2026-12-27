//! Un device de toolkit surveillé par les validation layers, avec une surface sans fenêtre au besoin.

use std::ops::Deref;

use oxydoras_ext_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_ext_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_ext_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_ext_vulkan::toolkit::context::device_selector::DeviceSelector;
use oxydoras_ext_vulkan::toolkit::context::instance::{DebuggerDescription, Instance, InstanceDescription};
use oxydoras_ext_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_ext_vulkan::toolkit::context::surface::Surface;
use oxydoras_ext_vulkan::toolkit::sync::fence::{Fence, FenceDescription};

use super::validation::Messages;
use super::{EXT_HEADLESS_SURFACE_NAME, load_vulkan, create_headless_surface, extension_available};

pub struct ToolkitContext {
    // Détruits dans cet ordre : `instance`, en dernier, voit aussi les objets oubliés.
    pub surface: Option<Surface>,
    pub device: Device,
    pub family: u32,
    pub instance: WatchedInstance,
}

impl ToolkitContext {
    pub fn new() -> Result<Self, VkError> {
        Self::with_options(&DeviceDescription::default())
    }

    /// Avec des options en plus.
    pub fn with_options(options: &DeviceDescription) -> Result<Self, VkError> {
        Self::create(&load_vulkan(), false, options)
    }

    /// `surface` vaut `None` si le pilote ne propose pas `VK_EXT_headless_surface`.
    pub fn with_surface() -> Result<Self, VkError> {
        let vulkan = load_vulkan();
        let available = extension_available(&vulkan, EXT_HEADLESS_SURFACE_NAME);
        Self::create(&vulkan, available, &DeviceDescription::default())
    }

    fn create(vulkan: &VkVulkan, with_surface: bool, options: &DeviceDescription) -> Result<Self, VkError> {
        // Le debugger active les validation layers. Il envoie aussi leurs messages à `tracing`, que ces tests n'affichent pas.
        let extensions: &[VkName] = if with_surface { &[VkName::new(KHR_SURFACE_NAME), VkName::new(EXT_HEADLESS_SURFACE_NAME)] } else { &[] };
        let description = InstanceDescription {
            application_name: c"tests de toolkit",
            application_version: 1,
            extensions,
            debugger: Some(DebuggerDescription::default()),
        };
        let instance = Instance::new(vulkan, &description)?;
        let raw_instance = instance.raw();
        let messages = Messages::listen(raw_instance.vulkan(), &raw_instance.handle());

        // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
        let surface = if with_surface {
            Some(unsafe { Surface::from_handle(&instance, create_headless_surface(raw_instance.vulkan(), &raw_instance.handle())) }?)
        } else {
            None
        };

        let extensions: &[VkName] = if with_surface { &[VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)] } else { &[] };
        let (physical_device, description) = DeviceSelector::select(&instance, surface.as_ref(), &DeviceDescription { extensions, ..*options })?;
        let device = Device::new(physical_device, &description)?;

        Ok(Self { surface, device, family: description.graphic_queue_family, instance: WatchedInstance { messages, instance } })
    }

    /// Enregistre des commandes, les envoie au GPU et attend qu'il ait fini.
    pub fn execute(&self, record: impl FnOnce(&CommandBuffer) -> Result<(), VkError>) -> Result<(), VkError> {
        let commands = CommandPool::new(&self.device, &CommandPoolDescription::new(self.family))?.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
        commands.begin()?;
        record(&commands)?;
        commands.end()?;

        let finished = Fence::new(&self.device, &FenceDescription::default())?;
        self.device.graphic_queue().submit(&SubmitDescription { command_buffers: &[&commands], ..Default::default() }, Some(&finished))?;
        assert!(finished.wait_for(u64::MAX)?);
        Ok(())
    }
}

/// S'utilise comme une `Instance`. À la fin du test, échoue si les validation layers ont signalé quelque chose.
pub struct WatchedInstance {
    messages: Messages,
    instance: Instance,
}

impl Deref for WatchedInstance {
    type Target = Instance;

    fn deref(&self) -> &Instance {
        &self.instance
    }
}

impl Drop for WatchedInstance {
    fn drop(&mut self) {
        self.messages.stop(self.instance.raw().vulkan(), &self.instance.raw().handle());

        // Paniquer pendant une panique arrêterait tout le programme, sans message.
        let messages = self.messages.take();
        if !std::thread::panicking() {
            assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
        }
    }
}
