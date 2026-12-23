use std::ffi::CStr;
use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use crate::errors::vk_error::VkError;
use crate::wrappers::debugger::RawDebuggerDescription;

pub struct RawInstanceDescription<'a> {
    pub enabled_extension: Vec<VkName<'a>>,
    pub enabled_layers: Vec<VkName<'a>>,
    pub application_name: &'a CStr,
    pub application_version: u32,
    pub engine_name: &'a CStr,
    pub engine_version: u32,
    pub api_version: u32,

    /// Reçoit les messages de la création et de la destruction de l'instance, que `RawDebugger` ne peut pas voir. Pour les
    /// autres, créer aussi un `RawDebugger`. Demande `VK_EXT_debug_utils` dans `enabled_extension`.
    pub debugger: Option<RawDebuggerDescription>,
}

#[derive(Debug)]
pub struct RawInstance {
    vulkan: VkVulkan,
    pub(crate) vk_handle: VkHandle,
}

impl RawInstance {
    pub fn new(vk_vulkan: &VkVulkan, description: &RawInstanceDescription) -> Result<Self, VkError> {
        let app_info = VkApplicationInfo::default()
            .application_name(description.application_name)
            .application_version(description.application_version)
            .engine_name(description.engine_name)
            .engine_version(description.engine_version)
            .api_version(description.api_version);

        let mut debugger = description.debugger.as_ref().map(RawDebuggerDescription::create_info);
        let mut create_info = VkInstanceCreateInfo::default().application_info(&app_info).set_enabled_layer_names(&description.enabled_layers).set_enabled_extension_names(&description.enabled_extension);
        if let Some(debugger) = &mut debugger {
            create_info = create_info.push_next(debugger);
        }

        let mut vk_handle = VkHandle::default();
        // SAFETY: la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { vk_vulkan.v1_0().vk_create_instance(&create_info, &mut vk_handle) };

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        // Ajoute les fonctions des extensions activées sur cette instance.
        // SAFETY: l'instance vient d'être créée, avec la même bibliothèque.
        let vulkan = match unsafe { vk_vulkan.for_instance(&vk_handle) } {
            Ok(vulkan) => vulkan,
            Err(erreur) => {
                // SAFETY: l'instance vient d'être créée, et rien ne s'en sert encore.
                unsafe { vk_vulkan.v1_0().vk_destroy_instance(&vk_handle) };
                return Err(erreur.into());
            }
        };

        Ok(Self { vulkan, vk_handle })
    }

    pub fn vulkan(&self) -> &VkVulkan {
        &self.vulkan
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }
}

impl Drop for RawInstance {
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyInstance.html>"]
    fn drop(&mut self) {
        // SAFETY: chaque objet créé avec l'instance garde un `Arc` vers elle : ils sont déjà tous détruits.
        unsafe { self.vulkan.v1_0().vk_destroy_instance(&self.vk_handle) }
    }
}

impl RawInstance {
    /// Utilisé par `RawPhysicalDevice::enumerate`, qui garde l'instance en vie avec chaque handle.
    pub(crate) fn enumerate_physical_devices(&self) -> Result<Vec<VkHandle>, VkError> {
        // SAFETY: l'instance est valide tant que `self` existe.
        Ok(unsafe { self.vulkan.v1_0().vk_enumerate_physical_devices(&self.vk_handle) }?)
    }
}
