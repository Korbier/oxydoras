//! Ce que partagent les tests de core qui se servent du GPU.

#[path = "../../../oxydoras-ext-vulkan/tests/common/mod.rs"]
pub mod vulkan;

use std::ffi::{CStr, c_void};
use std::sync::Mutex;

use oxydoras_core::error::CoreError;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::context::instance::DebuggerDescription;
use oxydoras_ext_vulkan::toolkit::context::surface::Surface;
use oxydoras_ext_vulkan::toolkit::context::{Context, ContextDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkBool32, VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT, VkDebugUtilsMessengerCallbackDataEXT, VkName};
use vulkan::{EXT_HEADLESS_SURFACE_NAME, create_headless_surface, extension_available, load_vulkan};

/// Les fautes signalées par les validation layers, dans tous les tests d'un même fichier.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(_: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
    let message = unsafe { CStr::from_ptr((*data).p_message) };
    if let Ok(mut messages) = MESSAGES.lock() {
        messages.push(message.to_string_lossy().into_owned());
    }
    VkBool32::VK_FALSE
}

pub fn assert_no_validation_message() {
    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
}

/// `None` si le pilote ne propose pas de surface sans fenêtre.
#[allow(dead_code)] // chaque fichier de test compile ce module, et n'en utilise qu'une partie
pub fn create_context() -> Result<Option<Context>, CoreError> {
    create_context_with(DeviceDescription::default())
}

/// La même chose, en choisissant les options du GPU.
pub fn create_context_with(device: DeviceDescription) -> Result<Option<Context>, CoreError> {
    let vulkan = load_vulkan();
    if !extension_available(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
        return Ok(None);
    }

    let description = ContextDescription {
        application_name: c"tests de core",
        application_version: 1,
        surface_extensions: &[VkName::new(EXT_HEADLESS_SURFACE_NAME)],
        device,
        // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
        debugger: Some(unsafe { DebuggerDescription::new(receive) }),
    };
    // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
    let context = Context::new(&vulkan, &description, |instance| unsafe { Surface::from_handle(instance, create_headless_surface(instance.raw().vulkan(), &instance.raw().handle())) })?;
    Ok(Some(context))
}
