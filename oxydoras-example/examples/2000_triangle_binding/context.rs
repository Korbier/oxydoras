use std::ffi::CStr;

use oxydoras_ext_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_ext_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_ext_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_ext_vulkan::binding::vk_library::VkLibrary;
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkResult;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_physical_device_memory_properties::VkPhysicalDeviceMemoryProperties;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkMemoryRequirements;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_physical_device_synchronization_2_features::VkPhysicalDeviceSynchronization2Features;

use crate::validation::{Messages, VALIDATION_FEATURES_NAME, ValidationFeatures};

/// Une instance, un device et sa queue graphique, avec les validation layers.
///
/// À la fermeture, le contexte détruit tout et arrête le programme avec une erreur si les validation layers ont signalé
/// quelque chose, y compris un objet que l'exemple a oublié de détruire.
pub struct VulkanContext {
    pub vulkan: VkVulkan,
    pub instance: VkHandle,
    pub physical_device: VkHandle,
    pub device: VkHandle,
    pub queue: VkHandle,
    pub family: u32,
    messages: Messages,
}

impl VulkanContext {
    /// `instance` et `device` : les extensions à activer en plus, ici celles qui ouvrent une fenêtre.
    pub fn new(instance: &[&CStr], device: &[&CStr]) -> Self {
        let (instance_extensions, device_extensions) = (instance, device);
        let global = load_vulkan();

        // Instance, avec les validation layers et l'extension qui transmet leurs messages.
        let application = VkApplicationInfo::default().application_name(c"2000_triangle_binding").api_version(VK_VERSION_1_3);
        let layers = [VkName::new(LAYER_KHRONOS_VALIDATION_NAME)];
        let mut extensions = vec![VkName::new(EXT_DEBUG_UTILS_NAME), VkName::new(VALIDATION_FEATURES_NAME)];
        extensions.extend(instance_extensions.iter().map(|name| VkName::new(name)));
        let mut checks = ValidationFeatures::synchronization();
        let info = VkInstanceCreateInfo::default().application_info(&application).set_enabled_layer_names(&layers).set_enabled_extension_names(&extensions).push_next(&mut checks);

        let mut instance = VkHandle::null();
        let result = unsafe { global.v1_0().vk_create_instance(&info, &mut instance) };
        assert_ne!(result, VkResult::VK_ERROR_LAYER_NOT_PRESENT, "installer le SDK Vulkan, voir oxydoras-example/README.md");
        check(result, "vkCreateInstance");

        // `for_instance` ajoute les fonctions des extensions activées sur l'instance.
        let global = unsafe { global.for_instance(&instance) }.expect("fonctions de l'instance");
        let messages = Messages::listen(&global, &instance);

        // Premier device de la liste, et sa première famille de queues graphiques.
        let physical_devices = unsafe { global.v1_0().vk_enumerate_physical_devices(&instance) }.expect("vkEnumeratePhysicalDevices");
        let physical_device = *physical_devices.first().expect("aucun pilote Vulkan trouvé");
        let families = unsafe { global.v1_0().vk_get_physical_device_queue_family_properties(&physical_device) };
        let family = families.iter().position(|family| family.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;

        let priorities = [1.0];
        let queues = [VkDeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&priorities)];
        let mut dynamic_rendering = VkPhysicalDeviceDynamicRenderingFeatures::enabled();
        let mut synchronization2 = VkPhysicalDeviceSynchronization2Features::enabled();
        let extensions: Vec<_> = device_extensions.iter().map(|name| VkName::new(name)).collect();
        let info = VkDeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&extensions).push_next(&mut dynamic_rendering).push_next(&mut synchronization2);

        let mut device = VkHandle::null();
        check(unsafe { global.v1_0().vk_create_device(&physical_device, &info, &mut device) }, "vkCreateDevice");

        // À partir d'ici, les fonctions mènent directement au pilote de ce device.
        let vulkan = unsafe { global.for_device(&device) }.expect("fonctions du device");
        let mut queue = VkHandle::null();
        unsafe { vulkan.v1_0().vk_get_device_queue(&device, family, 0, &mut queue) };

        Self { vulkan, instance, physical_device, device, queue, family, messages }
    }

    /// Alloue la mémoire que demande une ressource, dans un type qui possède `properties`.
    pub fn allocate(&self, requirements: &VkMemoryRequirements, properties: VkMemoryPropertyFlags) -> VkNonDispatchableHandle {
        let vk = self.vulkan.v1_0();

        let mut memory_properties = VkPhysicalDeviceMemoryProperties::default();
        unsafe { vk.vk_get_physical_device_memory_properties(&self.physical_device, &mut memory_properties) };

        // Le bit i de `memory_type_bits` indique si la ressource accepte le type de mémoire i.
        let memory_type_index =
            (0..memory_properties.memory_type_count).find(|&i| requirements.memory_type_bits & (1 << i) != 0 && memory_properties.memory_types[i as usize].property_flags.contains(properties)).expect("aucun type de mémoire ne convient");

        let info = VkMemoryAllocateInfo::default().allocation_size(requirements.size).memory_type_index(memory_type_index);
        let mut memory = VkNonDispatchableHandle::null();
        check(unsafe { vk.vk_allocate_memory(&self.device, &info, &mut memory) }, "vkAllocateMemory");
        memory
    }
}

impl Drop for VulkanContext {
    fn drop(&mut self) {
        let vk = self.vulkan.v1_0();

        // Même en cas d'échec, il faut tout détruire.
        let _ = unsafe { vk.vk_device_wait_idle(&self.device) };
        unsafe { vk.vk_destroy_device(&self.device) };
        self.messages.stop(&self.vulkan, &self.instance);
        unsafe { vk.vk_destroy_instance(&self.instance) };

        let messages = self.messages.take();

        // Si l'exemple échoue déjà, une seconde panique arrêterait tout le programme.
        if std::thread::panicking() {
            messages.iter().for_each(|message| eprintln!("validation : {message}"));
        } else {
            assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
        }
    }
}

/// Charge la bibliothèque Vulkan du système et les fonctions du binding.
///
/// La variable d'environnement `OXYDORAS_VULKAN` donne le chemin d'une autre bibliothèque, pour essayer une autre version de Vulkan.
fn load_vulkan() -> VkVulkan {
    let library = match std::env::var("OXYDORAS_VULKAN") {
        // SAFETY: celui qui lance l'exemple a choisi cette bibliothèque.
        Ok(path) => unsafe { VkLibrary::new(&path) },
        Err(_) => VkLibrary::system(),
    };
    let library = library.expect("installer un pilote Vulkan, voir oxydoras-example/README.md");

    VkVulkan::new(library).expect("une fonction du binding est absente du loader Vulkan")
}

/// Arrête l'exemple si `result` n'est pas `VK_SUCCESS`, en indiquant la ligne de l'appel.
#[track_caller]
pub fn check(result: VkResult, action: &str) {
    assert_eq!(result, VkResult::VK_SUCCESS, "échec : {action}");
}
