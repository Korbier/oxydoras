//! Exemple : choisir les messages de Vulkan à recevoir, et ne pas manquer ceux de l'instance elle-même.
//!
//! `010_messages.rs` montre la suite : `vk_debug_callback`, la fonction par défaut, les envoie à `tracing`.

mod commun;

use std::ffi::{CStr, c_void};
use std::sync::{Arc, Mutex};

use commun::charger_vulkan;
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT};
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_extension::vk_debug_callback;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT as Gravite, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBool32;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::instance::{RawInstance, RawInstanceDescription};

/// Tous les messages reçus, avec leur gravité.
static MESSAGES: Mutex<Vec<(Gravite, String)>> = Mutex::new(Vec::new());

unsafe extern "system" fn recevoir(gravite: Gravite, _: VkDebugUtilsMessageTypeFlagBitsEXT, donnees: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
    let message = unsafe { CStr::from_ptr((*donnees).p_message) };
    if let Ok(mut messages) = MESSAGES.lock() {
        messages.push((gravite, message.to_string_lossy().into_owned()));
    }
    VkBool32::VK_FALSE
}

fn messages_recus() -> Vec<(Gravite, String)> {
    std::mem::take(&mut MESSAGES.lock().unwrap())
}

fn creer_instance(debugger: Option<RawDebuggerDescription>) -> Result<Arc<RawInstance>, VkError> {
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"choix des messages",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
        debugger,
    };
    Ok(Arc::new(RawInstance::new(&charger_vulkan(), &description)?))
}

/// Un seul test, car les messages arrivent dans une variable globale.
#[test]
fn choisit_ses_messages() -> Result<(), VkError> {
    // SAFETY: `recevoir` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let serieux = unsafe { RawDebuggerDescription::new(recevoir) };
    let mut bavard = serieux;
    bavard.severities |= Gravite::VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT;

    // Par défaut, rien à signaler. Avec `INFO`, le chargement de Vulkan se raconte.
    for (description, attendu) in [(serieux, false), (bavard, true)] {
        let instance = creer_instance(None)?;
        let debugger = RawDebugger::new(&instance, &description)?;
        PhysicalDevice::enumerate(&instance)?;
        drop(debugger);
        drop(instance);
        assert_eq!(!messages_recus().is_empty(), attendu);
    }

    // Une faute commise exprès : un objet créé par le binding et jamais détruit. Vulkan le signale en détruisant
    // l'instance, quand aucun `RawDebugger` ne peut plus exister.
    for (description, attendu) in [(None, false), (Some(serieux), true)] {
        let instance = creer_instance(description)?;
        let info = VkDebugUtilsMessengerCreateInfoEXT::default().message_severity(Gravite::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT).pfn_user_callback(Some(vk_debug_callback));
        let mut oublie = VkNonDispatchableHandle::null();
        // SAFETY: l'instance est valide.
        unsafe { instance.vulkan().ext_debug_utils()?.vk_create_debug_utils_messenger_ext(&instance.handle(), &info, &mut oublie) }.into_result()?;
        drop(instance);

        let messages = messages_recus();
        assert_eq!(messages.iter().any(|(gravite, message)| *gravite == Gravite::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT && message.contains("vkDestroyInstance")), attendu, "{messages:?}");
    }
    Ok(())
}
