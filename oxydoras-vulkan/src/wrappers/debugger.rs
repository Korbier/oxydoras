use std::sync::Arc;
use crate::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackEXT, VkDebugUtilsMessengerCreateInfoEXT};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::RawInstance;

#[derive(Debug, Clone, Copy)]
pub struct RawDebuggerDescription {
    pub callback: VkDebugUtilsMessengerCallbackEXT,
}

#[derive(Debug)]
pub struct RawDebugger {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    instance: Arc<RawInstance>,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawDebugger {
    /// # Safety
    /// Vulkan appelle `callback` lui-même : elle doit lire ses paramètres comme la spécification le décrit, ne pas appeler
    /// Vulkan et ne pas laisser sortir de panique. `vk_debug_callback`, du binding, respecte ces règles.
    pub unsafe fn new(instance: &Arc<RawInstance>, description: &RawDebuggerDescription) -> Result<Self, VkError> {
        let debug_utils_messenger_create_info = VkDebugUtilsMessengerCreateInfoEXT::default().pfn_user_callback(description.callback);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: l'instance est valide, et l'appelant garantit `callback`.
        unsafe { instance.vulkan().ext_debug_utils()?.vk_create_debug_utils_messenger_ext(&instance.vk_handle, &debug_utils_messenger_create_info, &mut vk_handle) }.into_result()?;

        Ok(Self { vk_handle, instance: Arc::clone(instance) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawDebugger {
    fn drop(&mut self) {
        // Toujours `Ok` ici : `new` s'en est déjà servi, sur la même instance.
        if let Ok(debug_utils) = self.instance.vulkan().ext_debug_utils() {
            // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois.
            unsafe { debug_utils.vk_destroy_debug_utils_messenger_ext(&self.instance.vk_handle, self.vk_handle) };
        }
    }
}
