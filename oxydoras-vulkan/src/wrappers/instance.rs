use std::ffi::CStr;
use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use crate::errors::vk_error::VkError;

pub struct RawInstanceDescription<'a> {
    pub enabled_extension: Vec<VkName<'a>>,
    pub enabled_layers: Vec<VkName<'a>>,
    pub application_name: &'a CStr,
    pub application_version: u32,
    pub engine_name: &'a CStr,
    pub engine_version: u32,
    pub api_version: u32,
}

#[derive(Debug, Default)]
pub struct RawInstance {
    pub(crate) vk_handle: VkHandle,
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
///
impl RawInstance {
    pub fn new(vk_vulkan: &VkVulkan, description: &RawInstanceDescription) -> Result<Self, VkError> {
        let mut vk_instance = RawInstance::default();

        let app_info = VkApplicationInfo::default()
            .application_name(description.application_name)
            .application_version(description.application_version)
            .engine_name(description.engine_name)
            .engine_version(description.engine_version)
            .api_version(description.api_version);

        let create_info = VkInstanceCreateInfo::default().application_info(&app_info).set_enabled_layer_names(&description.enabled_layers).set_enabled_extension_names(&description.enabled_extension);

        let result = vk_vulkan.v1_0().vk_create_instance(&create_info, &mut vk_instance.vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(vk_instance)
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyInstance.html>"]
    pub fn destroy(&self, vk_vulkan: &VkVulkan) {
        vk_vulkan.v1_0().vk_destroy_instance(&self.vk_handle)
    }
}

//Public
impl RawInstance {
    pub fn enumerate_physical_devices(&self, vk_vulkan: &VkVulkan) -> Result<Vec<VkHandle>, VkError> {
        Ok(vk_vulkan.v1_0().vk_enumerate_physical_devices(&self.vk_handle)?)
    }
}
