use std::ffi::{c_char};
use std::fmt::Display;
use std::sync::{Arc, RwLock};
use crate::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME, KHR_WIN32_SURFACE_NAME};
use crate::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use crate::binding::constants::versions::VK_VERSION_1_4;
use crate::binding::make_api_version;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use crate::errors::vk_error::VkError;
use crate::engine::debugger::debugger_callbacks::DebuggerCallbacks;
use crate::engine::device_selection::physical_device_selection::PhysicalDeviceSelection;
use crate::engine::device_selection::physical_device_selector::PhysicalDeviceSelector;
use crate::engine::swapchain::managed_swap_chain::{ManagedSwapChain, ManagedSwapChainDescription};
use crate::wrappers::debugger::{Debugger, DebuggerDescription};
use crate::wrappers::device::{Device, DeviceDescription};
use crate::wrappers::instance::{Instance, InstanceDescription};
use crate::wrappers::physical_device::PhysicalDevice;
use crate::wrappers::surface::Surface;

pub struct VulkanContextDescription {

    pub app_name: *const c_char,
    pub app_version: u32,

    pub window_width: u32,
    pub window_height: u32,

    pub frame_count: u32,

    pub enable_debugger: bool,
    pub enable_vsync: bool,

}

#[derive(Debug)]
pub struct VulkanContext {

    vulkan: Arc<VkVulkan>,
    instance: Instance,
    surface: Surface,
    physical_device_selection: PhysicalDeviceSelection,
    device: Device,

    swap_chain: RwLock<ManagedSwapChain>,
    swap_chain_description: ManagedSwapChainDescription,

    debugger: Option<Debugger>,

}

impl VulkanContext {

    pub fn new<F>(vk_vulkan: VkVulkan, surface_factory: F, description: &VulkanContextDescription) -> Result<Self, VkError>
    where
        F: FnOnce(&Instance) -> Result<Surface, VkError>,
    {

        let instance = VulkanContext::create_instance(&vk_vulkan, &description)?;
        let surface = surface_factory(&instance)?;
        let physical_device_selection = PhysicalDeviceSelector::select(&vk_vulkan, &instance, &surface,)?;
        let device = VulkanContext::create_device(&vk_vulkan, &physical_device_selection)?;

        let swap_chain_description = ManagedSwapChainDescription {
            width: description.window_width,
            height: description.window_height,
            vsync: description.enable_vsync,
            frame_count: description.frame_count,
            queue_indices: physical_device_selection.queue_indices
        };

        let swap_chain = VulkanContext::create_swap_chain(&vk_vulkan, &instance, &physical_device_selection, &device, &surface, &swap_chain_description)?;
        let debugger = if description.enable_debugger {
           Some(VulkanContext::create_debugger(&vk_vulkan, &instance)?)
        }  else {
            None
        };

        Ok(VulkanContext {
            vulkan: Arc::new(vk_vulkan),
            instance,
            surface,
            physical_device_selection,
            device,
            swap_chain: RwLock::new(swap_chain),
            swap_chain_description,
            debugger,
        })

    }

    pub fn vulkan(&self) -> &VkVulkan {
        &self.vulkan
    }

    pub fn destroy(&self) {

        if let Some(debugger) = &self.debugger {
            debugger.destroy(&self.vulkan(), &self.instance);
        }

        self.swap_chain().destroy(&self.vulkan(), &self.instance, &self.device,);
        self.device.destroy(&self.vulkan());
        self.surface.destroy(&self.vulkan(), &self.instance);
        self.instance.destroy(&self.vulkan());

    }

}

impl VulkanContext {

    pub fn recreate_swap_chain(&self) -> Result<(), VkError> {

        self.device.wait_idle(&self.vulkan)?;

        let new_swap_chain = ManagedSwapChain::new(
            &self.vulkan,
            &self.instance,
            &self.physical_device_selection,
            &self.device,
            &self.surface,
            &self.swap_chain_description,
        )?;

        // `unwrap_or_else(PoisonError::into_inner)` : si un panic a eu lieu ailleurs pendant que ce
        // verrou etait tenu, le RwLock est marque "empoisonne" par la std lib, ce qui ferait
        // paniquer TOUTE la lib au prochain lock/unlock via un simple `.unwrap()` — meme pour un
        // thread qui n'a rien a voir avec le panic original. La section critique protegee ici
        // (mem::replace sur `current`) ne peut pas elle-meme paniquer, donc l'etat du swapchain
        // reste coherent meme si le lock est marque empoisonne pour une autre raison : on recupere
        // simplement la valeur interne au lieu de propager le poisoning.
        let mut current = self.swap_chain.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        let old_swap_chain = std::mem::replace(&mut *current, new_swap_chain);

        old_swap_chain.destroy(
            &self.vulkan,
            &self.instance,
            &self.device
        );

        Ok(())
    }
}


//Public
impl VulkanContext {

    pub fn instance(&self) -> &Instance {
        &self.instance
    }

    pub fn physical_device_selection(&self) -> &PhysicalDeviceSelection {
        &self.physical_device_selection
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn physical_device(&self) -> &PhysicalDevice {
        &self.physical_device_selection.physical_device
    }

    pub fn swap_chain(&self) -> std::sync::RwLockReadGuard<'_, ManagedSwapChain> {
        // Meme raisonnement que dans `recreate_swap_chain` : on recupere la valeur meme si le
        // RwLock est marque empoisonne, plutot que de faire paniquer tout appelant de ce getter
        // (potentiellement sur le chemin de rendu a chaque frame) a cause d'un panic survenu
        // ailleurs.
        self.swap_chain.read().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn frames_in_flight(&self) -> u32 {
        self.swap_chain().swap_chain_image_count()
    }

    pub fn surface(&self) -> &Surface {
        &self.surface
    }

}

impl Display for VulkanContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>,) -> std::fmt::Result {
        write!(f, "{}\n", self.instance)?;
        write!(f, "{}\n", self.surface)?;
        write!(f, "{}\n", self.physical_device_selection.physical_device)?;
        write!(f, "{}\n", self.device)
    }
}

//Private
impl VulkanContext {
    fn create_instance(vk_vulkan: &VkVulkan, description: &VulkanContextDescription) -> Result<Instance, VkError> {
        Instance::new(
            &vk_vulkan,
            &InstanceDescription {
                enabled_extension:
                    if description.enable_debugger {
                        vec![
                            KHR_SURFACE_NAME.as_ptr(),
                            KHR_WIN32_SURFACE_NAME.as_ptr(),
                            EXT_DEBUG_UTILS_NAME.as_ptr(),
                        ]
                    } else {
                        vec![
                            KHR_SURFACE_NAME.as_ptr(),
                            KHR_WIN32_SURFACE_NAME.as_ptr(),
                        ]
                    },
                enabled_layers: vec![
                    LAYER_KHRONOS_VALIDATION_NAME.as_ptr(),
                ],
                application_name: description.app_name,
                application_version: description.app_version,
                engine_name: c"MyEngine".as_ptr(),
                engine_version: make_api_version(0, 1, 0, 0),
                api_version: VK_VERSION_1_4
            },
        )
    }

    fn create_device(vk_vulkan: &VkVulkan, physical_device_selection: &PhysicalDeviceSelection) -> Result<Device, VkError> {
        let supported_features = physical_device_selection.physical_device.features();
        let enabled_features = VkPhysicalDeviceFeatures {
            multi_draw_indirect: supported_features.multi_draw_indirect,
            draw_indirect_first_instance: supported_features.draw_indirect_first_instance,
            ..Default::default()
        };

        Device::new(
            &vk_vulkan,
            &physical_device_selection.physical_device,
            &DeviceDescription {
                enabled_extensions: &[
                    KHR_SWAPCHAIN_EXTENSION_NAME.as_ptr()
                ],
                enabled_features: &enabled_features,
                graphic_queue_indice: physical_device_selection.queue_indices.graphics_family,
                transfer_queue_indice: physical_device_selection.queue_indices.transfer_family,
                compute_queue_indice: physical_device_selection.queue_indices.compute_family,
                present_queue_indice: physical_device_selection.queue_indices.present_family,
            },
        )
    }

    pub fn create_swap_chain(vk_vulkan: &VkVulkan, instance: &Instance, physical_device_selection: &PhysicalDeviceSelection, device: &Device, surface: &Surface, description: &ManagedSwapChainDescription) -> Result<ManagedSwapChain, VkError> {
        ManagedSwapChain::new(
            &vk_vulkan,
            &instance,
            &physical_device_selection,
            &device,
            &surface,
            description
        )
    }

    fn create_debugger(vk_vulkan: &VkVulkan, instance: &Instance) -> Result<Debugger, VkError> {
        Debugger::new(&vk_vulkan, &instance, DebuggerDescription {
            callback: DebuggerCallbacks::CONSOLE
        })
    }

}