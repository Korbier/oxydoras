//! Exemple : choisir une queue, vérifier une fonctionnalité, créer un device et charger ses fonctions.

mod common;

use std::ffi::{CStr, c_char, c_void};

use common::{load_vulkan, check};
use oxydoras_ext_vulkan::binding::constants::versions::{VK_VERSION_1_1, VK_VERSION_1_3};
use oxydoras_ext_vulkan::binding::vk_chain::{VkExtends, VkTaggedStructure};
use oxydoras_ext_vulkan::binding::vk_load_error::VkLoadError;
use oxydoras_ext_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_1::vk_physical_device_properties_2::VkPhysicalDeviceProperties2;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;

fn create_instance(vulkan: &VkVulkan, api_version: u32) -> (VkHandle, VkHandle) {
    let application = VkApplicationInfo::default().api_version(api_version);
    let info = VkInstanceCreateInfo::default().application_info(&application);
    let mut instance = VkHandle::null();
    check(unsafe { vulkan.v1_0().vk_create_instance(&info, &mut instance) }, "vkCreateInstance");

    let physical_devices = unsafe { vulkan.v1_0().vk_enumerate_physical_devices(&instance) }.expect("vkEnumeratePhysicalDevices");
    (instance, *physical_devices.first().expect("aucun pilote Vulkan trouvé"))
}

#[test]
fn creates_a_device_with_dynamic_rendering() {
    let vulkan = load_vulkan();
    let (instance, physical_device) = create_instance(&vulkan, VK_VERSION_1_3);

    // Une famille regroupe des queues identiques. Il en faut une qui accepte les commandes graphiques.
    let families = unsafe { vulkan.v1_0().vk_get_physical_device_queue_family_properties(&physical_device) };
    let family = families.iter().position(|family| family.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;

    // Le GPU remplit la structure chaînée : on lit ensuite ce qu'il sait faire.
    let mut dynamic_rendering = VkPhysicalDeviceDynamicRenderingFeatures::default();
    let mut features = VkPhysicalDeviceFeatures2::default().push_next(&mut dynamic_rendering);
    unsafe { vulkan.v1_1().vk_get_physical_device_features_2(&physical_device, &mut features) };
    assert!(dynamic_rendering.dynamic_rendering.as_bool(), "dynamic rendering n'est pas disponible");

    // La même structure, chaînée cette fois à la création, active la fonctionnalité.
    let priorities = [1.0];
    let queues = [VkDeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&priorities)];
    let info = VkDeviceCreateInfo::default().queue_create_infos(&queues).push_next(&mut dynamic_rendering);
    let mut device = VkHandle::null();
    check(unsafe { vulkan.v1_0().vk_create_device(&physical_device, &info, &mut device) }, "vkCreateDevice");

    // `for_device` évite le relais du loader à chaque appel. À partir d'ici, on n'utilise plus que lui.
    let vulkan = unsafe { vulkan.for_device(&device) }.expect("fonctions du device");
    let mut queue = VkHandle::null();
    unsafe { vulkan.v1_0().vk_get_device_queue(&device, family, 0, &mut queue) };
    assert!(!queue.is_null());
    check(unsafe { vulkan.v1_0().vk_queue_wait_idle(&queue) }, "vkQueueWaitIdle");

    unsafe {
        vulkan.v1_0().vk_destroy_device(&device);
        vulkan.v1_0().vk_destroy_instance(&instance);
    }
}

#[test]
fn for_device_rejects_a_device_that_is_too_old() {
    let vulkan = load_vulkan();

    // Le binding a besoin de Vulkan 1.3, mais l'application n'annonce que la 1.1.
    let (instance, physical_device) = create_instance(&vulkan, VK_VERSION_1_1);

    let priorities = [1.0];
    let queues = [VkDeviceQueueCreateInfo::default().queue_priorities(&priorities)];
    let info = VkDeviceCreateInfo::default().queue_create_infos(&queues);
    let mut device = VkHandle::null();
    check(unsafe { vulkan.v1_0().vk_create_device(&physical_device, &info, &mut device) }, "vkCreateDevice");

    let error = unsafe { vulkan.for_device(&device) }.unwrap_err();
    assert!(matches!(error, VkLoadError::Command { name } if name == c"vkCmdBeginRendering"), "{error}");

    // `for_device` a échoué, mais `vulkan` permet encore de tout détruire.
    unsafe {
        vulkan.v1_0().vk_destroy_device(&device);
        vulkan.v1_0().vk_destroy_instance(&instance);
    }
}

/// `VkPhysicalDeviceDriverProperties`, que le binding ne propose pas : une structure ajoutée depuis l'extérieur.
#[repr(C)]
struct DriverProperties {
    s_type: VkInfoStructureType,
    p_next: *mut c_void,
    driver_id: i32,
    driver_name: [c_char; 256],
    driver_info: [c_char; 256],
    conformance_version: [u8; 4],
}

// SAFETY: la structure est `repr(C)`, commence par `s_type` puis `p_next`, et ses champs sont privés.
unsafe impl VkTaggedStructure for DriverProperties {}
// SAFETY: vk.xml déclare `structextends="VkPhysicalDeviceProperties2"` pour cette structure.
unsafe impl VkExtends<VkPhysicalDeviceProperties2<'_>> for DriverProperties {}

#[test]
fn reads_the_driver_name() {
    let vulkan = load_vulkan();
    let (instance, physical_device) = create_instance(&vulkan, VK_VERSION_1_3);

    // Les propriétés de base et celles du pilote arrivent en un seul appel.
    let mut driver = DriverProperties {
        s_type: VkInfoStructureType(1_000_196_000),
        p_next: std::ptr::null_mut(),
        driver_id: 0,
        driver_name: [0; 256],
        driver_info: [0; 256],
        conformance_version: [0; 4],
    };
    let mut properties = VkPhysicalDeviceProperties2::default().push_next(&mut driver);
    unsafe { vulkan.v1_1().vk_get_physical_device_properties_2(&physical_device, &mut properties) };
    assert!(properties.properties.api_version >= VK_VERSION_1_1);

    // SAFETY: Vulkan garantit un nom terminé par un zéro.
    let name = unsafe { CStr::from_ptr(driver.driver_name.as_ptr()) };
    println!("pilote : {}", name.to_string_lossy()); // visible avec --nocapture
    assert!(!name.is_empty());

    unsafe { vulkan.v1_0().vk_destroy_instance(&instance) };
}
