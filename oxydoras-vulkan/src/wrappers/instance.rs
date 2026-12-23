use std::ffi::c_char;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use crate::errors::vk_error::VkError;

pub struct InstanceDescription {
    pub enabled_extension: Vec<*const c_char>,
    pub enabled_layers: Vec<*const c_char>,
    pub application_name: *const c_char,
    pub application_version: u32,
    pub engine_name: *const c_char,
    pub engine_version: u32,
    pub api_version: u32
}

#[derive(Debug, Default)]
pub struct Instance {
    pub(crate) vk_handle: VkHandle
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
impl Instance {

    pub fn new(vk_vulkan: &VkVulkan, description: &InstanceDescription,) -> Result<Self, VkError> {

        let mut vk_instance = Instance::default();

        let app_info = VkApplicationInfo {
            application_name: description.application_name,
            application_version: description.application_version,
            engine_name: description.engine_name,
            engine_version: description.engine_version,
            api_version: description.api_version,
            ..Default::default()
        };

        let create_info = VkInstanceCreateInfo {
            enabled_extension_count: description.enabled_extension.len() as _,
            enabled_layer_count: description.enabled_layers.len() as _,
            pp_enabled_extension_names: description.enabled_extension.as_ptr(),
            pp_enabled_layer_names: description.enabled_layers.as_ptr(),
            p_application_info: &app_info,
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_instance(&create_info, &mut vk_instance.vk_handle);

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
        vk_vulkan.vk_vulkan_1_0.vk_destroy_instance(&self.vk_handle)
    }
}

//Public
impl Instance {

    pub fn enumerate_physical_devices(&self, vk_vulkan: &VkVulkan) -> Result<Vec<VkHandle>, VkError> {

        let mut physical_devices = Vec::new();

        let result = vk_vulkan.vk_vulkan_1_0.vk_enumerate_physical_devices(&self.vk_handle, &mut physical_devices,);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(physical_devices)

    }

}