use std::ffi::CStr;

use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkResult;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkCommandBufferUsageFlags, VkMemoryPropertyFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_physical_device_memory_properties::VkPhysicalDeviceMemoryProperties;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkMemoryRequirements};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_physical_device_synchronization_2_features::VkPhysicalDeviceSynchronization2Features;

use super::validation::{Messages, VALIDATION_FEATURES_NAME, ValidationFeatures};
use super::verifier;

/// Une instance, un device et sa queue graphique, avec les validation layers.
///
/// À la fin du test, le contexte détruit tout et fait échouer le test si les validation layers ont signalé
/// quelque chose, y compris un objet que le test a oublié de détruire.
pub struct Contexte {
    pub vulkan: VkVulkan,
    pub instance: VkHandle,
    pub physical_device: VkHandle,
    pub device: VkHandle,
    pub queue: VkHandle,
    pub famille: u32,
    command_pool: VkNonDispatchableHandle,
    messages: Messages,
}

impl Contexte {
    pub fn new() -> Self {
        Self::avec_extensions(&[], &[])
    }

    /// Active en plus des extensions de l'instance et du device, par exemple pour ouvrir une fenêtre.
    pub fn avec_extensions(instance: &[&CStr], device: &[&CStr]) -> Self {
        let (extensions_instance, extensions_device) = (instance, device);
        let global = super::charger_vulkan();

        // Instance, avec les validation layers et l'extension qui transmet leurs messages.
        let application = VkApplicationInfo::default().application_name(c"tests oxydoras").api_version(VK_VERSION_1_3);
        let layers = [LAYER_KHRONOS_VALIDATION_NAME.as_ptr()];
        let mut extensions = vec![EXT_DEBUG_UTILS_NAME.as_ptr(), VALIDATION_FEATURES_NAME.as_ptr()];
        extensions.extend(extensions_instance.iter().map(|nom| nom.as_ptr()));
        let mut controles = ValidationFeatures::synchronisation();
        let info = VkInstanceCreateInfo::default()
            .application_info(&application)
            .set_enabled_layer_names(&layers)
            .set_enabled_extension_names(&extensions)
            .push_next(&mut controles);
        let mut instance = VkHandle::null();
        let resultat = global.v1_0().vk_create_instance(&info, &mut instance);
        assert_ne!(
            resultat,
            VkResult::VK_ERROR_LAYER_NOT_PRESENT,
            "installer les validation layers, voir oxydoras-vulkan/tests/README.md"
        );
        verifier(resultat, "vkCreateInstance");
        // `for_instance` ajoute les fonctions des extensions activées sur l'instance.
        let global = global.for_instance(&instance).expect("fonctions de l'instance");
        let messages = Messages::ecouter(&global, &instance);

        // Premier device de la liste, et sa première famille de queues graphiques.
        let mut physical_devices = Vec::new();
        verifier(
            global.v1_0().vk_enumerate_physical_devices(&instance, &mut physical_devices),
            "vkEnumeratePhysicalDevices",
        );
        let physical_device = *physical_devices.first().expect("aucun pilote Vulkan trouvé");
        let mut familles = Vec::new();
        global.v1_0().vk_get_physical_device_queue_family_properties(&physical_device, &mut familles);
        let famille = familles
            .iter()
            .position(|famille| famille.queue_flags.is_graphics())
            .expect("aucune queue graphique") as u32;

        let priorites = [1.0];
        let queues = [VkDeviceQueueCreateInfo::default().queue_family_index(famille).queue_priorities(&priorites)];
        let mut dynamic_rendering = VkPhysicalDeviceDynamicRenderingFeatures::enabled();
        let mut synchronization2 = VkPhysicalDeviceSynchronization2Features::enabled();
        let extensions: Vec<_> = extensions_device.iter().map(|nom| nom.as_ptr()).collect();
        let info = VkDeviceCreateInfo::default()
            .queue_create_infos(&queues)
            .enabled_extension_names(&extensions)
            .push_next(&mut dynamic_rendering)
            .push_next(&mut synchronization2);
        let mut device = VkHandle::null();
        verifier(global.v1_0().vk_create_device(&physical_device, &info, &mut device), "vkCreateDevice");

        // À partir d'ici, les fonctions mènent directement au pilote de ce device.
        let vulkan = global.for_device(&device).expect("fonctions du device");
        let mut queue = VkHandle::null();
        vulkan.v1_0().vk_get_device_queue(&device, famille, 0, &mut queue);

        let info = VkCommandPoolCreateInfo { queue_family_index: famille, ..Default::default() };
        let mut command_pool = VkNonDispatchableHandle::null();
        verifier(vulkan.v1_0().vk_create_command_pool(&device, &info, &mut command_pool), "vkCreateCommandPool");

        Self { vulkan, instance, physical_device, device, queue, famille, command_pool, messages }
    }

    /// Enregistre des commandes, les soumet et attend que le GPU ait fini.
    pub fn executer(&self, enregistrer: impl FnOnce(&VkHandle)) {
        let vk = self.vulkan.v1_0();

        let info = VkCommandBufferAllocateInfo {
            command_pool: self.command_pool.0,
            command_buffer_count: 1,
            ..Default::default()
        };
        // Le command buffer est libéré avec le command pool, à la fin du test.
        let mut command_buffers = [VkHandle::null()];
        verifier(vk.vk_allocate_command_buffers(&self.device, &info, &mut command_buffers), "vkAllocateCommandBuffers");
        let commandes = &command_buffers[0];

        let info = VkCommandBufferBeginInfo::new(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT);
        verifier(vk.vk_begin_command_buffer(commandes, &info), "vkBeginCommandBuffer");
        enregistrer(commandes);
        verifier(vk.vk_end_command_buffer(commandes), "vkEndCommandBuffer");

        let mut fence = VkNonDispatchableHandle::null();
        verifier(vk.vk_create_fence(&self.device, &VkFenceCreateInfo::default(), &mut fence), "vkCreateFence");
        let soumission = VkSubmitInfo::default().command_buffers(&command_buffers);
        verifier(vk.vk_queue_submit(&self.queue, &[soumission], fence), "vkQueueSubmit");
        verifier(vk.vk_wait_for_fences(&self.device, &[fence], VkBool32::VK_TRUE, u64::MAX), "vkWaitForFences");
        vk.vk_destroy_fence(&self.device, fence);
    }

    /// Alloue la mémoire que demande une ressource, dans un type qui possède `proprietes`.
    pub fn allouer(&self, besoins: &VkMemoryRequirements, proprietes: VkMemoryPropertyFlags) -> VkNonDispatchableHandle {
        let vk = self.vulkan.v1_0();

        let mut memoires = VkPhysicalDeviceMemoryProperties::default();
        vk.vk_get_physical_device_memory_properties(&self.physical_device, &mut memoires);
        // Le bit i de `memory_type_bits` indique si la ressource accepte le type de mémoire i.
        let memory_type_index = (0..memoires.memory_type_count)
            .find(|&i| {
                besoins.memory_type_bits & (1 << i) != 0
                    && memoires.memory_types[i as usize].property_flags.contains(proprietes)
            })
            .expect("aucun type de mémoire ne convient");

        let info = VkMemoryAllocateInfo { allocation_size: besoins.size, memory_type_index, ..Default::default() };
        let mut memoire = VkNonDispatchableHandle::null();
        verifier(vk.vk_allocate_memory(&self.device, &info, &mut memoire), "vkAllocateMemory");
        memoire
    }

    /// Renvoie les messages de validation reçus, et les oublie : ils ne feront pas échouer le test.
    ///
    /// Sert aux tests qui commettent une faute exprès.
    pub fn prendre_messages(&self) -> Vec<String> {
        self.messages.prendre()
    }
}

impl Drop for Contexte {
    fn drop(&mut self) {
        let vk = self.vulkan.v1_0();
        // Même en cas d'échec, il faut tout détruire.
        let _ = vk.vk_device_wait_idle(&self.device);
        vk.vk_destroy_command_pool(&self.device, self.command_pool);
        vk.vk_destroy_device(&self.device);
        self.messages.arreter(&self.vulkan, &self.instance);
        vk.vk_destroy_instance(&self.instance);

        let messages = self.messages.prendre();
        // Si le test échoue déjà, une seconde panique arrêterait tout le programme.
        if std::thread::panicking() {
            messages.iter().for_each(|message| eprintln!("validation : {message}"));
        } else {
            assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
        }
    }
}
