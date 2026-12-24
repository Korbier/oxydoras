//! Exemple : choisir les messages de Vulkan à recevoir, et ne pas manquer ceux de l'instance elle-même.
//!
//! `010_messages.rs` montre la suite : `vk_debug_callback`, la fonction par défaut, les envoie à `tracing`.

mod common;

use std::ffi::{CStr, c_void};
use std::sync::{Arc, Mutex};

use common::load_vulkan;
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT};
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_extension::vk_debug_callback;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT as Severity, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBool32;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::wrappers::{RawDebugger, RawDebuggerDescription, RawInstance, RawInstanceDescription};

/// Tous les messages reçus, avec leur gravité.
static MESSAGES: Mutex<Vec<(Severity, String)>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(severity: Severity, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
    let message = unsafe { CStr::from_ptr((*data).p_message) };
    if let Ok(mut messages) = MESSAGES.lock() {
        messages.push((severity, message.to_string_lossy().into_owned()));
    }
    VkBool32::VK_FALSE
}

fn received_messages() -> Vec<(Severity, String)> {
    std::mem::take(&mut MESSAGES.lock().unwrap())
}

fn create_instance(debugger: Option<RawDebuggerDescription>) -> Result<Arc<RawInstance>, VkError> {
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
    Ok(Arc::new(RawInstance::new(&load_vulkan(), &description)?))
}

/// Un seul test, car les messages arrivent dans une variable globale.
#[test]
fn selects_its_messages() -> Result<(), VkError> {
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let quiet = unsafe { RawDebuggerDescription::new(receive) };
    let mut verbose = quiet;
    verbose.severities |= Severity::VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT;

    // Par défaut, rien à signaler. Avec `INFO`, le chargement de Vulkan se raconte.
    for (description, expected) in [(quiet, false), (verbose, true)] {
        let instance = create_instance(None)?;
        let debugger = RawDebugger::new(&instance, &description)?;
        PhysicalDevice::enumerate(&instance)?;
        drop(debugger);
        drop(instance);
        assert_eq!(!received_messages().is_empty(), expected);
    }

    // Une faute commise exprès : un objet créé par le binding et jamais détruit. Vulkan le signale en détruisant
    // l'instance, quand aucun `RawDebugger` ne peut plus exister.
    for (description, expected) in [(None, false), (Some(quiet), true)] {
        let instance = create_instance(description)?;
        let info = VkDebugUtilsMessengerCreateInfoEXT::default().message_severity(Severity::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT).pfn_user_callback(Some(vk_debug_callback));
        let mut forgotten = VkNonDispatchableHandle::null();
        // SAFETY: l'instance est valide.
        unsafe { instance.vulkan().ext_debug_utils()?.vk_create_debug_utils_messenger_ext(&instance.handle(), &info, &mut forgotten) }.into_result()?;
        drop(instance);

        let messages = received_messages();
        assert_eq!(messages.iter().any(|(severity, message)| *severity == Severity::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT && message.contains("vkDestroyInstance")), expected, "{messages:?}");
    }
    Ok(())
}
