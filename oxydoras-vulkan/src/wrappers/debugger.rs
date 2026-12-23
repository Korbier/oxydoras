use std::ffi::c_void;
use std::sync::Arc;
use crate::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT};
use crate::binding::vk_extension::vk_debug_utils::vk_extension::vk_debug_callback;
use crate::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::RawInstance;

/// La fonction que Vulkan appelle pour chaque message.
pub type RawDebuggerCallback = unsafe extern "system" fn(VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT, *const VkDebugUtilsMessengerCallbackDataEXT, *mut c_void) -> VkBool32;

/// Par défaut, les avertissements et les erreurs, envoyés à `tracing` par `vk_debug_callback`.
#[derive(Debug, Clone, Copy)]
pub struct RawDebuggerDescription {
    /// Privée : voir le contrat de `new`.
    callback: RawDebuggerCallback,

    /// `INFO` et `VERBOSE` parlent surtout du chargement de Vulkan : à ajouter pour comprendre un problème d'installation.
    pub severities: VkDebugUtilsMessageSeverityFlagBitsEXT,

    pub types: VkDebugUtilsMessageTypeFlagBitsEXT,
}

impl RawDebuggerDescription {
    /// Les avertissements et les erreurs, reçus par `callback`.
    ///
    /// # Safety
    /// Vulkan appelle `callback` lui-même : elle doit lire ses paramètres comme la spécification le décrit, ne pas appeler
    /// Vulkan et ne pas laisser sortir de panique.
    pub unsafe fn new(callback: RawDebuggerCallback) -> Self {
        Self {
            callback,
            severities: VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT,
            types: VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT
                | VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT
                | VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT,
        }
    }

    pub(crate) fn create_info(&self) -> VkDebugUtilsMessengerCreateInfoEXT<'static> {
        VkDebugUtilsMessengerCreateInfoEXT::default().message_severity(self.severities).message_type(self.types).pfn_user_callback(Some(self.callback))
    }
}

impl Default for RawDebuggerDescription {
    fn default() -> Self {
        // SAFETY: `vk_debug_callback` respecte le contrat de `new`.
        unsafe { Self::new(vk_debug_callback) }
    }
}

#[derive(Debug)]
pub struct RawDebugger {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    instance: Arc<RawInstance>,
}

impl RawDebugger {
    /// Il ne reçoit rien pendant la création et la destruction de l'instance : voir `RawInstanceDescription::debugger`.
    pub fn new(instance: &Arc<RawInstance>, description: &RawDebuggerDescription) -> Result<Self, VkError> {
        let debug_utils_messenger_create_info = description.create_info();

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: l'instance est valide, et `callback` respecte le contrat de `RawDebuggerDescription::new`.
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
