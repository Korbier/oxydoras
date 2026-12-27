//! Exemple : afficher les messages de Vulkan avec `tracing`, grâce à `vk_debug_callback`.
//!
//! `vk_debug_callback` donne à chaque message un niveau : error, warn, info ou debug. L'application choisit ensuite
//! ce qu'elle affiche en installant un abonné. Dans le moteur, une ligne au début de `main` suffit :
//! `tracing_subscriber::fmt().with_max_level(Level::WARN).init()`.

mod common;

use std::ffi::CStr;
use std::io::{self, Write};
use std::ptr;
use std::sync::{Arc, Mutex};

use common::{load_vulkan, check};
use oxydoras_ext_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_ext_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_ext_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT};
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_extension::vk_debug_callback;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT as Severity, VkDebugUtilsMessageTypeFlagBitsEXT, VkDebugUtilsMessengerCallbackDataFlagsEXT};
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use tracing::Level;

/// Garde en mémoire ce que l'abonné écrirait dans le terminal, pour le vérifier.
#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Renvoie ce qui s'affiche pendant `action`, à partir du niveau donné.
fn display(level: Level, action: impl FnOnce()) -> String {
    let output = Output::default();
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt().with_max_level(level).with_writer(move || writer.clone()).finish();
    tracing::subscriber::with_default(subscriber, action);

    let bytes = output.0.lock().unwrap();
    String::from_utf8(bytes.clone()).unwrap()
}

/// Appelle `vk_debug_callback` comme le ferait Vulkan.
fn send(severity: Severity, message: &CStr) {
    let data = VkDebugUtilsMessengerCallbackDataEXT {
        s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT,
        p_next: ptr::null(),
        flags: VkDebugUtilsMessengerCallbackDataFlagsEXT::empty(),
        p_message_id_name: ptr::null(),
        message_id_number: 7,
        p_message: message.as_ptr(),
        queue_label_count: 0,
        p_queue_labels: ptr::null(),
        cmd_buf_label_count: 0,
        p_cmd_buf_labels: ptr::null(),
        object_count: 0,
        p_objects: ptr::null(),
    };

    // SAFETY: `data` est valide pendant l'appel.
    let result = unsafe { vk_debug_callback(severity, VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT, &data, ptr::null_mut()) };
    assert!(!result.as_bool(), "VK_TRUE ferait échouer l'appel Vulkan en cours");
}

fn send_one_message_per_severity() {
    send(Severity::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT, c"une erreur");
    send(Severity::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT, c"un avertissement");
    send(Severity::VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT, c"une information");
    send(Severity::VK_DEBUG_UTILS_MESSAGE_SEVERITY_VERBOSE_BIT_EXT, c"un detail");
}

#[test]
fn displays_a_mistake_reported_by_the_layers() {
    let displayed = display(Level::WARN, || {
        let vulkan = load_vulkan();
        let application = VkApplicationInfo::default().api_version(VK_VERSION_1_3);
        let layers = [VkName::new(LAYER_KHRONOS_VALIDATION_NAME)];
        let extensions = [VkName::new(EXT_DEBUG_UTILS_NAME)];

        // Chaîné à l'instance, il reçoit aussi les messages de sa création et de sa destruction.
        let mut messages = VkDebugUtilsMessengerCreateInfoEXT::default().pfn_user_callback(Some(vk_debug_callback));
        let info = VkInstanceCreateInfo::default().application_info(&application).set_enabled_layer_names(&layers).set_enabled_extension_names(&extensions).push_next(&mut messages);
        let mut instance = VkHandle::null();
        check(unsafe { vulkan.v1_0().vk_create_instance(&info, &mut instance) }, "vkCreateInstance");
        let vulkan = unsafe { vulkan.for_instance(&instance) }.expect("fonctions de l'instance");
        let debug = vulkan.ext_debug_utils().expect("activée plus haut");

        // Celui-ci reçoit les messages du reste du programme.
        let info = VkDebugUtilsMessengerCreateInfoEXT::default().pfn_user_callback(Some(vk_debug_callback));
        let mut messenger = VkNonDispatchableHandle::null();
        check(unsafe { debug.vk_create_debug_utils_messenger_ext(&instance, &info, &mut messenger) }, "vkCreateDebugUtilsMessengerEXT");

        // Une faute commise exprès : un messager qui n'écoute aucun type de message.
        let info = VkDebugUtilsMessengerCreateInfoEXT::default().message_type(VkDebugUtilsMessageTypeFlagBitsEXT::empty()).pfn_user_callback(Some(vk_debug_callback));
        let mut faulty = VkNonDispatchableHandle::null();
        let _ = unsafe { debug.vk_create_debug_utils_messenger_ext(&instance, &info, &mut faulty) };

        if !faulty.is_null() {
            unsafe { debug.vk_destroy_debug_utils_messenger_ext(&instance, faulty) };
        }
        unsafe {
            debug.vk_destroy_debug_utils_messenger_ext(&instance, messenger);
            vulkan.v1_0().vk_destroy_instance(&instance);
        }
    });

    assert!(displayed.contains("ERROR") && displayed.contains("VUID-VkDebugUtilsMessengerCreateInfoEXT-messageType"), "{displayed}");
}

#[test]
fn gives_a_level_to_each_severity() {
    let displayed = display(Level::DEBUG, send_one_message_per_severity);

    // L'abonné écrit le niveau en tête de ligne, et le message sur la ligne suivante.
    let lines: Vec<&str> = displayed.lines().collect();
    for (pair, (level, message)) in lines.chunks(2).zip([("ERROR", "une erreur"), ("WARN", "un avertissement"), ("INFO", "une information"), ("DEBUG", "un detail")]) {
        assert!(pair[0].contains(level) && pair[1] == message, "{displayed}");
    }
    assert_eq!(lines.len(), 8, "{displayed}");
}

#[test]
fn filters_the_messages_by_level() {
    let displayed = display(Level::WARN, send_one_message_per_severity);
    assert!(displayed.contains("une erreur") && displayed.contains("un avertissement"), "{displayed}");
    assert!(!displayed.contains("une information") && !displayed.contains("un detail"), "{displayed}");
}

#[test]
fn survives_a_subscriber_that_panics() {
    // Une panique dans l'abonné ne doit pas arrêter le programme : on perd le message, pas l'application.
    let subscriber = tracing_subscriber::fmt().with_writer(|| -> io::Stdout { panic!("panique voulue par le test") }).finish();
    tracing::subscriber::with_default(subscriber, || send(Severity::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT, c"perdu"));
}
