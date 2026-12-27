//! Exemple : charger Vulkan, créer une instance et lister les GPU.

mod common;

use std::error::Error;

use common::{load_vulkan, check};
use oxydoras_ext_vulkan::binding::constants::versions::{VK_VERSION_1_0, VK_VERSION_1_3};
use oxydoras_ext_vulkan::binding::vk_library::VkLibrary;
use oxydoras_ext_vulkan::binding::vk_load_error::VkLoadError;
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkResult;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;

#[test]
fn creates_an_instance_and_lists_the_gpus() {
    let vulkan = load_vulkan();

    // `application` est une variable à part : `info` n'en garde que l'adresse, elle doit donc vivre jusqu'à
    // la création. Le compilateur refuse le code si ce n'est pas le cas.
    let application = VkApplicationInfo::default().application_name(c"exemple").engine_name(c"oxydoras").api_version(VK_VERSION_1_3);

    let info = VkInstanceCreateInfo::default().application_info(&application);

    let mut instance = VkHandle::null();
    check(unsafe { vulkan.v1_0().vk_create_instance(&info, &mut instance) }, "vkCreateInstance");
    assert!(!instance.is_null());

    let physical_devices = unsafe { vulkan.v1_0().vk_enumerate_physical_devices(&instance) }.expect("vkEnumeratePhysicalDevices");
    assert!(!physical_devices.is_empty(), "aucun pilote Vulkan trouvé");

    for physical_device in &physical_devices {
        let mut properties = VkPhysicalDeviceProperties::default();
        unsafe { vulkan.v1_0().vk_get_physical_device_properties(physical_device, &mut properties) };

        let name = properties.name();
        println!("{} ({})", name.to_string_lossy(), properties.device_type); // visible avec --nocapture

        assert!(!name.is_empty());
        assert!(properties.api_version >= VK_VERSION_1_0);
    }

    unsafe { vulkan.v1_0().vk_destroy_instance(&instance) };
}

#[test]
fn rejects_an_unknown_layer() {
    let vulkan = load_vulkan();

    let layers = [VkName::new(c"VK_LAYER_does_not_exist")];
    let info = VkInstanceCreateInfo::default().set_enabled_layer_names(&layers);
    let mut instance = VkHandle::null();

    let result = unsafe { vulkan.v1_0().vk_create_instance(&info, &mut instance) };
    assert_eq!(result, VkResult::VK_ERROR_LAYER_NOT_PRESENT);
}

#[test]
fn reports_a_missing_library() {
    // SAFETY: cette bibliothèque n'existe pas, rien n'est exécuté.
    let error = unsafe { VkLibrary::new("vulkan-missing") }.unwrap_err();
    assert!(matches!(&error, VkLoadError::Library { path, .. } if path == "vulkan-missing"));

    // `source` garde l'explication du système, que les outils d'affichage d'erreurs vont chercher.
    let cause = error.source().expect("la cause donnée par le système");
    println!("{error} ({cause})"); // visible avec --nocapture
}

#[test]
fn loads_the_system_vulkan() {
    let library = VkLibrary::system().expect("installer le loader Vulkan, voir oxydoras-ext-vulkan/tests/README.md");
    println!("{library}");
}

#[test]
fn displays_a_name_without_trailing_nul() {
    // Vulkan termine toujours ses noms par un zéro. Si on l'oublie, l'affichage ne doit pas lire la suite.
    let properties = VkPhysicalDeviceProperties { device_name: [b'A' as _; 256], ..Default::default() };
    assert!(properties.name().is_empty());
    assert!(!properties.to_string().contains('A'));
}
