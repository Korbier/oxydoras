//! Garde les messages des validation layers, reçus avec l'extension `VK_EXT_debug_utils`.

use std::ffi::{CStr, c_char, c_void};
use std::ptr;
use std::sync::{Arc, Mutex};

use oxydoras_ext_vulkan::binding::vk_chain::{VkExtends, VkTaggedStructure};
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT};
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_ext_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkBool32;

use crate::context::check;

pub const VALIDATION_FEATURES_NAME: &CStr = c"VK_EXT_validation_features";

/// `VkValidationFeaturesEXT` : active des contrôles que les layers ne font pas par défaut.
///
/// Elle ne sert qu'à vérifier le programme : sa déclaration est ici, et non dans le binding.
#[repr(C)]
pub struct ValidationFeatures {
    s_type: VkInfoStructureType,
    p_next: *const c_void,
    enabled_count: u32,
    p_enabled: *const i32,
    disabled_count: u32,
    p_disabled: *const i32,
}

impl ValidationFeatures {
    /// Demande la vérification des barrières : accès simultanés, attentes manquantes.
    pub fn synchronization() -> Self {
        const SYNCHRONIZATION_VALIDATION: &[i32] = &[4];
        Self {
            s_type: VkInfoStructureType(1_000_247_000),
            p_next: ptr::null(),
            enabled_count: SYNCHRONIZATION_VALIDATION.len() as u32,
            p_enabled: SYNCHRONIZATION_VALIDATION.as_ptr(),
            disabled_count: 0,
            p_disabled: ptr::null(),
        }
    }
}

// SAFETY: la structure est `repr(C)`, commence par `s_type` puis `p_next`, et ses champs sont privés.
unsafe impl VkTaggedStructure for ValidationFeatures {}
// SAFETY: vk.xml déclare `structextends="VkInstanceCreateInfo"` pour cette structure.
unsafe impl VkExtends<VkInstanceCreateInfo<'_>> for ValidationFeatures {}

/// Garde les messages reçus pour une instance.
pub struct Messages {
    received: Arc<Mutex<Vec<String>>>,
    messenger: VkNonDispatchableHandle,
}

impl Messages {
    /// `vulkan` doit venir de `for_instance`, avec `VK_EXT_debug_utils` activée.
    pub fn listen(vulkan: &VkVulkan, instance: &VkHandle) -> Self {
        let received = Arc::new(Mutex::new(Vec::new()));
        let mut info = VkDebugUtilsMessengerCreateInfoEXT::default()
            .message_severity(VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT)
            .message_type(VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT)
            .pfn_user_callback(Some(receive));

        // Rendue telle quelle à `receive`. `Messages` garde `received` en vie aussi longtemps que le messager.
        info.p_user_data = Arc::as_ptr(&received) as *mut c_void;

        let mut messenger = VkNonDispatchableHandle::null();
        let debug = vulkan.ext_debug_utils().expect("VK_EXT_debug_utils n'est pas activée");
        check(unsafe { debug.vk_create_debug_utils_messenger_ext(instance, &info, &mut messenger) }, "vkCreateDebugUtilsMessengerEXT");
        Self { received, messenger }
    }

    /// Renvoie les messages reçus depuis le dernier appel, et vide la liste.
    pub fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.received.lock().unwrap())
    }

    /// À appeler après la destruction du device et avant celle de l'instance.
    pub fn stop(&self, vulkan: &VkVulkan, instance: &VkHandle) {
        let debug = vulkan.ext_debug_utils().expect("VK_EXT_debug_utils n'est pas activée");
        unsafe { debug.vk_destroy_debug_utils_messenger_ext(instance, self.messenger) };
    }
}

/// Appelée par les validation layers, pendant l'appel Vulkan fautif.
unsafe extern "system" fn receive(_severity: VkDebugUtilsMessageSeverityFlagBitsEXT, _type: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, p_user_data: *mut c_void) -> VkBool32 {
    let text = |string: *const c_char| {
        if string.is_null() {
            return String::new();
        }

        // SAFETY: les layers donnent des chaînes C valides pendant l'appel.
        unsafe { CStr::from_ptr(string) }.to_string_lossy().into_owned()
    };

    // SAFETY: `p_user_data` est l'adresse donnée dans `listen`, et `data` est valide pendant l'appel.
    let (received, data) = unsafe { (&*(p_user_data as *const Mutex<Vec<String>>), &*data) };

    // L'identifiant de la règle, à chercher dans la spécification, puis l'explication.
    let message = format!("{} : {}", text(data.p_message_id_name), text(data.p_message));

    // Pas de `unwrap` : une panique ne doit pas traverser le code C qui nous appelle.
    if let Ok(mut received) = received.lock() {
        received.push(message);
    }
    VkBool32::VK_FALSE // VK_TRUE ferait échouer l'appel Vulkan en cours
}
