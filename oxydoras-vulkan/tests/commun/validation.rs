//! Reçoit les messages des validation layers, avec l'extension `VK_EXT_debug_utils`.
//!
//! Les déclarations de l'extension sont écrites ici, réduites au nécessaire. Quand le binding les fournira
//! dans `vk_extension`, elles pourront être remplacées par les siennes.

use std::ffi::{CStr, c_char, c_void};
use std::ptr;
use std::sync::{Arc, Mutex};

use oxydoras_vulkan::binding::VkVoidResult;
use oxydoras_vulkan::binding::vk_chain::{VkExtends, VkTaggedStructure};
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkResult};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBool32;

pub const VALIDATION_FEATURES_NAME: &CStr = c"VK_EXT_validation_features";

const SEVERITE_AVERTISSEMENT: u32 = 0x0000_0100;
const SEVERITE_ERREUR: u32 = 0x0000_1000;
const TYPE_VALIDATION: u32 = 0x0000_0002;

/// `VkValidationFeaturesEXT` : active des contrôles que les layers ne font pas par défaut.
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
    pub fn synchronisation() -> Self {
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

/// Début de `VkDebugUtilsMessengerCallbackDataEXT` : la suite n'est pas lue.
#[repr(C)]
struct DonneesMessage {
    s_type: VkInfoStructureType,
    p_next: *const c_void,
    flags: u32,
    p_message_id_name: *const c_char,
    message_id_number: i32,
    p_message: *const c_char,
}

type Rappel = unsafe extern "system" fn(u32, u32, *const DonneesMessage, *mut c_void) -> VkBool32;

/// `VkDebugUtilsMessengerCreateInfoEXT`
#[repr(C)]
struct MessengerCreateInfo {
    s_type: VkInfoStructureType,
    p_next: *const c_void,
    flags: u32,
    message_severity: u32,
    message_type: u32,
    rappel: Rappel,
    p_user_data: *mut c_void,
}

type CreateMessenger = unsafe extern "system" fn(
    VkHandle,
    *const MessengerCreateInfo,
    *const c_void,
    *mut VkNonDispatchableHandle,
) -> VkResult;
type DestroyMessenger = unsafe extern "system" fn(VkHandle, VkNonDispatchableHandle, *const c_void);

/// Garde les messages reçus pour une instance.
pub struct Messages {
    recus: Arc<Mutex<Vec<String>>>,
    messenger: VkNonDispatchableHandle,
    detruire: DestroyMessenger,
}

impl Messages {
    pub fn ecouter(vulkan: &VkVulkan, instance: &VkHandle) -> Self {
        let recus = Arc::new(Mutex::new(Vec::new()));
        let info = MessengerCreateInfo {
            s_type: VkInfoStructureType(1_000_128_004),
            p_next: ptr::null(),
            flags: 0,
            message_severity: SEVERITE_AVERTISSEMENT | SEVERITE_ERREUR,
            message_type: TYPE_VALIDATION,
            rappel: recevoir,
            p_user_data: Arc::as_ptr(&recus) as *mut c_void,
        };

        let charger = |nom| vulkan.v1_0().vk_get_instance_proc_addr(instance, nom);
        // SAFETY: les types correspondent aux signatures de l'extension, activée sur cette instance.
        let (creer, detruire) = unsafe {
            (
                std::mem::transmute::<VkVoidResult, Option<CreateMessenger>>(charger(c"vkCreateDebugUtilsMessengerEXT"))
                    .expect("vkCreateDebugUtilsMessengerEXT est absente"),
                std::mem::transmute::<VkVoidResult, Option<DestroyMessenger>>(charger(c"vkDestroyDebugUtilsMessengerEXT"))
                    .expect("vkDestroyDebugUtilsMessengerEXT est absente"),
            )
        };

        let mut messenger = VkNonDispatchableHandle::null();
        // SAFETY: `info` vit pendant l'appel, et `recus` vit aussi longtemps que le messenger.
        super::verifier(
            unsafe { creer(*instance, &info, ptr::null(), &mut messenger) },
            "vkCreateDebugUtilsMessengerEXT",
        );
        Self { recus, messenger, detruire }
    }

    /// Renvoie les messages reçus depuis le dernier appel, et vide la liste.
    pub fn prendre(&self) -> Vec<String> {
        std::mem::take(&mut *self.recus.lock().unwrap())
    }

    /// À appeler après la destruction du device et avant celle de l'instance.
    pub fn arreter(&mut self, instance: &VkHandle) {
        // SAFETY: le messenger vient de cette instance, qui existe encore.
        unsafe { (self.detruire)(*instance, self.messenger, ptr::null()) }
    }
}

/// Appelée par les validation layers, pendant l'appel Vulkan fautif.
unsafe extern "system" fn recevoir(
    _severite: u32,
    _type: u32,
    donnees: *const DonneesMessage,
    p_user_data: *mut c_void,
) -> VkBool32 {
    let texte = |chaine: *const c_char| {
        if chaine.is_null() {
            return String::new();
        }
        // SAFETY: les layers donnent des chaînes C valides pendant l'appel.
        unsafe { CStr::from_ptr(chaine) }.to_string_lossy().into_owned()
    };
    // SAFETY: `p_user_data` est l'adresse donnée dans `ecouter`, et `donnees` est valide pendant l'appel.
    let (recus, donnees) = unsafe { (&*(p_user_data as *const Mutex<Vec<String>>), &*donnees) };
    // L'identifiant de la règle, à chercher dans la spécification, puis l'explication.
    let message = format!("{} : {}", texte(donnees.p_message_id_name), texte(donnees.p_message));
    // Pas de `unwrap` : une panique ne doit pas traverser le code C qui nous appelle.
    if let Ok(mut recus) = recus.lock() {
        recus.push(message);
    }
    VkBool32::VK_FALSE // VK_TRUE ferait échouer l'appel Vulkan en cours
}
