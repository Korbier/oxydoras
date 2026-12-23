use crate::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackEXT, VkDebugUtilsMessengerCreateInfoEXT};
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::RawInstance;

#[derive(Debug, Clone, Copy)]
pub struct RawDebuggerDescription {
    pub callback: VkDebugUtilsMessengerCallbackEXT,
}

#[derive(Debug, Default)]
pub struct RawDebugger {
    pub(crate) vk_handle: VkNonDispatchableHandle,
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
impl RawDebugger {
    pub fn new(vk_vulkan: &VkVulkan, instance: &RawInstance, description: RawDebuggerDescription) -> Result<Self, VkError> {
        let mut debugger = RawDebugger::default();

        let debug_utils_messenger_create_info = VkDebugUtilsMessengerCreateInfoEXT::default().pfn_user_callback(description.callback);

        vk_vulkan.ext_debug_utils()?.vk_create_debug_utils_messenger_ext(&instance.vk_handle, &debug_utils_messenger_create_info, &mut debugger.vk_handle).into_result()?;

        Ok(debugger)
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, instance: &RawInstance) -> Result<(), VkError> {
        vk_vulkan.ext_debug_utils()?.vk_destroy_debug_utils_messenger_ext(&instance.vk_handle, self.vk_handle);
        Ok(())
    }
}
