use crate::binding::vk_allocator::VkAllocationCallbacks;
use crate::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT};
use crate::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::borrow::Cow;
use std::ffi::{CStr, c_void};
use std::{panic, ptr};

/// Les fonctions de `VK_EXT_debug_utils`.
#[derive(Debug)]
pub struct VkExtDebugUtils {
    vk_create_debug_utils_messenger_ext: VkCreateDebugUtilsMessengerEXT,
    vk_destroy_debug_utils_messenger_ext: VkDestroyDebugUtilsMessengerEXT,
}

impl VkExtDebugUtils {
    /// # Safety
    /// `instance` est valide.
    pub(crate) unsafe fn new(vulkan: &vk_vulkan_1_0::vk_vulkan::VkVulkan10, instance: &VkHandle) -> Result<Self, VkLoadError> {
        // SAFETY: chaque type est la signature de la fonction demandée.
        unsafe {
            Ok(Self {
                vk_create_debug_utils_messenger_ext: vulkan.vk_get_instance_proc(instance, c"vkCreateDebugUtilsMessengerEXT")?,
                vk_destroy_debug_utils_messenger_ext: vulkan.vk_get_instance_proc(instance, c"vkDestroyDebugUtilsMessengerEXT")?,
            })
        }
    }
}

type VkCreateDebugUtilsMessengerEXT = unsafe extern "system" fn(instance: VkHandle, p_create_info: *const VkDebugUtilsMessengerCreateInfoEXT, p_allocator: *const VkAllocationCallbacks, p_messenger: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyDebugUtilsMessengerEXT = unsafe extern "system" fn(instance: VkHandle, messenger: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

// SAFETY (tous les appels de ce bloc) : chaque fonction vient de `new`, avec sa signature, et la bibliothèque reste
// chargée tant que `VkVulkan` existe. Les pointeurs viennent de références ou de slices valides pendant l'appel. La
// validité des handles et l'ordre des appels sont garantis par l'appelant : voir `# Safety` sur chaque fonction.
impl VkExtDebugUtils {
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateDebugUtilsMessengerEXT.html>"]
    /// # Safety
    /// La fonction de rappel de `create_info` ne doit pas paniquer, et `p_user_data` reste valide tant que `messenger` existe.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_debug_utils_messenger_ext(&self, instance: &VkHandle, create_info: &VkDebugUtilsMessengerCreateInfoEXT, messenger: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_debug_utils_messenger_ext)(*instance, create_info, ptr::null(), messenger) }
    }

    /// À appeler avant la destruction de l'instance.
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyDebugUtilsMessengerEXT.html>"]
    /// # Safety
    /// `messenger` vient de `instance` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_debug_utils_messenger_ext(&self, instance: &VkHandle, messenger: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_debug_utils_messenger_ext)(*instance, messenger, ptr::null()) }
    }
}

/// Transmet chaque message à `tracing`, avec le niveau qui correspond à sa gravité.
///
/// À donner à `VkDebugUtilsMessengerCreateInfoEXT::pfn_user_callback`. Les messages ne s'affichent que si
/// l'application a installé un abonné `tracing`, par exemple `tracing_subscriber::fmt().init()`.
///
/// | Gravité | Niveau |
/// | --- | --- |
/// | `ERROR` | `error` |
/// | `WARNING` | `warn` |
/// | `INFO` | `info` |
/// | `VERBOSE` | `debug` |
///
/// # Safety
/// À faire appeler par Vulkan : `p_callback_data` doit être valide.
pub unsafe extern "system" fn vk_debug_callback(
    message_severity: VkDebugUtilsMessageSeverityFlagBitsEXT,
    message_type: VkDebugUtilsMessageTypeFlagBitsEXT,
    p_callback_data: *const VkDebugUtilsMessengerCallbackDataEXT,
    _user_data: *mut c_void,
) -> VkBool32 {
    // SAFETY: Vulkan garantit un pointeur valide pendant l'appel.
    let callback_data = unsafe { *p_callback_data };
    let message_id_number = callback_data.message_id_number;

    let message = if callback_data.p_message.is_null() {
        Cow::from("")
    } else {
        // SAFETY: le pointeur n'est pas nul, et Vulkan garantit une chaîne terminée par un zéro.
        unsafe { CStr::from_ptr(callback_data.p_message).to_string_lossy() }
    };

    // L'abonné `tracing` est du code de l'application : il peut paniquer. Une panique qui sort d'une fonction
    // `extern "system"` arrête le programme, donc on la retient ici. Seul le message est perdu.
    let _ = panic::catch_unwind(|| {
        if message_severity.contains(VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT) {
            tracing::error!("[{message_type:?}][{message_id_number}]\n{message}");
        } else if message_severity.contains(VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT) {
            tracing::warn!("[{message_type:?}][{message_id_number}]\n{message}");
        } else if message_severity.contains(VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT) {
            tracing::info!("[{message_type:?}][{message_id_number}]\n{message}");
        } else {
            tracing::debug!("[{message_type:?}][{message_id_number}]\n{message}");
        }
    });

    VkBool32::VK_FALSE
}
