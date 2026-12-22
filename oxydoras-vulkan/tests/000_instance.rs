//! Exemple : charger Vulkan, créer une instance et lister les GPU.

mod commun;

use std::ffi::CStr;

use commun::{charger_vulkan, verifier};
use oxydoras_vulkan::binding::constants::versions::{VK_VERSION_1_0, VK_VERSION_1_3};
use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_load_error::VkLoadError;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkResult;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;

#[test]
fn cree_une_instance_et_liste_les_gpu() {
    
    let vulkan = charger_vulkan();

    // `application` est une variable à part : `info` n'en garde que l'adresse, elle doit donc vivre jusqu'à
    // la création. Le compilateur refuse le code si ce n'est pas le cas.
    let application = VkApplicationInfo::default()
        .application_name(c"exemple")
        .engine_name(c"oxydoras")
        .api_version(VK_VERSION_1_3);

    let info = VkInstanceCreateInfo::default().application_info(&application);

    let mut instance = VkHandle::null();   
    verifier(vulkan.v1_0().vk_create_instance(&info, &mut instance), "vkCreateInstance");
    assert!(!instance.is_null());

    let mut physical_devices = Vec::new();
    verifier(vulkan.v1_0().vk_enumerate_physical_devices(&instance, &mut physical_devices), "vkEnumeratePhysicalDevices",);
    assert!(!physical_devices.is_empty(), "aucun pilote Vulkan trouvé");

    for physical_device in &physical_devices {

        let mut proprietes = VkPhysicalDeviceProperties::default();
        vulkan.v1_0().vk_get_physical_device_properties(physical_device, &mut proprietes);
        
        // SAFETY: Vulkan garantit un nom terminé par un zéro.
        let nom = unsafe { CStr::from_ptr(proprietes.device_name.as_ptr()) };
        println!("{} ({})", nom.to_string_lossy(), proprietes.device_type); // visible avec --nocapture

        assert!(!nom.is_empty());
        assert!(proprietes.api_version >= VK_VERSION_1_0);
        
    }

    vulkan.v1_0().vk_destroy_instance(&instance);

}

#[test]
fn refuse_une_layer_inconnue() {
    
    let vulkan = charger_vulkan();

    let layers = [c"VK_LAYER_qui_n_existe_pas".as_ptr()];
    let info = VkInstanceCreateInfo::default().set_enabled_layer_names(&layers);
    let mut instance = VkHandle::null();

    let resultat = vulkan.v1_0().vk_create_instance(&info, &mut instance);
    assert_eq!(resultat, VkResult::VK_ERROR_LAYER_NOT_PRESENT);
    
}

#[test]
fn signale_une_bibliotheque_introuvable() {
    let erreur = VkLibrary::new("vulkan-introuvable").unwrap_err();
    assert!(matches!(erreur, VkLoadError::Library { path, .. } if path == "vulkan-introuvable"));
}
