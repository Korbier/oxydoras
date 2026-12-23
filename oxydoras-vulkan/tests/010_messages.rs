//! Exemple : afficher les messages de Vulkan avec `tracing`, grâce à `vk_debug_callback`.
//!
//! `vk_debug_callback` donne à chaque message un niveau : error, warn, info ou debug. L'application choisit ensuite
//! ce qu'elle affiche en installant un abonné. Dans le moteur, une ligne au début de `main` suffit :
//! `tracing_subscriber::fmt().with_max_level(Level::WARN).init()`.

mod commun;

use std::ffi::CStr;
use std::io::{self, Write};
use std::ptr;
use std::sync::{Arc, Mutex};

use commun::{charger_vulkan, verifier};
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT};
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_extension::vk_debug_callback;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT as Gravite, VkDebugUtilsMessageTypeFlagBitsEXT, VkDebugUtilsMessengerCallbackDataFlagsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use tracing::Level;

/// Garde en mémoire ce que l'abonné écrirait dans le terminal, pour le vérifier.
#[derive(Clone, Default)]
struct Sortie(Arc<Mutex<Vec<u8>>>);

impl Write for Sortie {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(octets)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Renvoie ce qui s'affiche pendant `action`, à partir du niveau donné.
fn afficher(niveau: Level, action: impl FnOnce()) -> String {
    let sortie = Sortie::default();
    let ecrire = sortie.clone();
    let abonne = tracing_subscriber::fmt().with_max_level(niveau).with_writer(move || ecrire.clone()).finish();
    tracing::subscriber::with_default(abonne, action);

    let octets = sortie.0.lock().unwrap();
    String::from_utf8(octets.clone()).unwrap()
}

/// Appelle `vk_debug_callback` comme le ferait Vulkan.
fn envoyer(gravite: Gravite, message: &CStr) {
    let donnees = VkDebugUtilsMessengerCallbackDataEXT {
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

    // SAFETY: `donnees` est valide pendant l'appel.
    let resultat = unsafe { vk_debug_callback(gravite, VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT, &donnees, ptr::null_mut()) };
    assert!(!resultat.as_bool(), "VK_TRUE ferait échouer l'appel Vulkan en cours");
}

fn envoyer_un_message_par_gravite() {
    envoyer(Gravite::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT, c"une erreur");
    envoyer(Gravite::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT, c"un avertissement");
    envoyer(Gravite::VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT, c"une information");
    envoyer(Gravite::VK_DEBUG_UTILS_MESSAGE_SEVERITY_VERBOSE_BIT_EXT, c"un detail");
}

#[test]
fn affiche_une_faute_signalee_par_les_layers() {
    let affiche = afficher(Level::WARN, || {
        let vulkan = charger_vulkan();
        let application = VkApplicationInfo::default().api_version(VK_VERSION_1_3);
        let layers = [VkName::new(LAYER_KHRONOS_VALIDATION_NAME)];
        let extensions = [VkName::new(EXT_DEBUG_UTILS_NAME)];

        // Chaîné à l'instance, il reçoit aussi les messages de sa création et de sa destruction.
        let mut messages = VkDebugUtilsMessengerCreateInfoEXT::default().pfn_user_callback(Some(vk_debug_callback));
        let info = VkInstanceCreateInfo::default().application_info(&application).set_enabled_layer_names(&layers).set_enabled_extension_names(&extensions).push_next(&mut messages);
        let mut instance = VkHandle::null();
        verifier(unsafe { vulkan.v1_0().vk_create_instance(&info, &mut instance) }, "vkCreateInstance");
        let vulkan = unsafe { vulkan.for_instance(&instance) }.expect("fonctions de l'instance");
        let debug = vulkan.ext_debug_utils().expect("activée plus haut");

        // Celui-ci reçoit les messages du reste du programme.
        let info = VkDebugUtilsMessengerCreateInfoEXT::default().pfn_user_callback(Some(vk_debug_callback));
        let mut messager = VkNonDispatchableHandle::null();
        verifier(unsafe { debug.vk_create_debug_utils_messenger_ext(&instance, &info, &mut messager) }, "vkCreateDebugUtilsMessengerEXT");

        // Une faute commise exprès : un messager qui n'écoute aucun type de message.
        let info = VkDebugUtilsMessengerCreateInfoEXT::default().message_type(VkDebugUtilsMessageTypeFlagBitsEXT::empty()).pfn_user_callback(Some(vk_debug_callback));
        let mut fautif = VkNonDispatchableHandle::null();
        let _ = unsafe { debug.vk_create_debug_utils_messenger_ext(&instance, &info, &mut fautif) };

        if !fautif.is_null() {
            unsafe { debug.vk_destroy_debug_utils_messenger_ext(&instance, fautif) };
        }
        unsafe {
            debug.vk_destroy_debug_utils_messenger_ext(&instance, messager);
            vulkan.v1_0().vk_destroy_instance(&instance);
        }
    });

    assert!(affiche.contains("ERROR") && affiche.contains("VUID-VkDebugUtilsMessengerCreateInfoEXT-messageType"), "{affiche}");
}

#[test]
fn donne_un_niveau_a_chaque_gravite() {
    let affiche = afficher(Level::DEBUG, envoyer_un_message_par_gravite);

    // L'abonné écrit le niveau en tête de ligne, et le message sur la ligne suivante.
    let lignes: Vec<&str> = affiche.lines().collect();
    for (paire, (niveau, message)) in lignes.chunks(2).zip([("ERROR", "une erreur"), ("WARN", "un avertissement"), ("INFO", "une information"), ("DEBUG", "un detail")]) {
        assert!(paire[0].contains(niveau) && paire[1] == message, "{affiche}");
    }
    assert_eq!(lignes.len(), 8, "{affiche}");
}

#[test]
fn filtre_les_messages_par_niveau() {
    let affiche = afficher(Level::WARN, envoyer_un_message_par_gravite);
    assert!(affiche.contains("une erreur") && affiche.contains("un avertissement"), "{affiche}");
    assert!(!affiche.contains("une information") && !affiche.contains("un detail"), "{affiche}");
}

#[test]
fn survit_a_un_abonne_qui_panique() {
    // Une panique dans l'abonné ne doit pas arrêter le programme : on perd le message, pas l'application.
    let abonne = tracing_subscriber::fmt().with_writer(|| -> io::Stdout { panic!("panique voulue par le test") }).finish();
    tracing::subscriber::with_default(abonne, || envoyer(Gravite::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT, c"perdu"));
}
