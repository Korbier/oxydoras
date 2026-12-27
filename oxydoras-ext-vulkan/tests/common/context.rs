use std::ffi::CStr;

use oxydoras_ext_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_ext_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_ext_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkResult;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkCommandBufferUsageFlags, VkMemoryPropertyFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_physical_device_memory_properties::VkPhysicalDeviceMemoryProperties;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkMemoryRequirements};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_physical_device_synchronization_2_features::VkPhysicalDeviceSynchronization2Features;

use super::validation::{Messages, VALIDATION_FEATURES_NAME, ValidationFeatures};
use super::check;

/// Une instance, un device et sa queue graphique, avec les validation layers.
///
/// À la fin du test, le contexte détruit tout et fait échouer le test si les validation layers ont signalé
/// quelque chose, y compris un objet que le test a oublié de détruire.
pub struct TestContext {
    pub vulkan: VkVulkan,
    pub instance: VkHandle,
    pub physical_device: VkHandle,
    pub device: VkHandle,
    pub queue: VkHandle,
    pub family: u32,
    command_pool: VkNonDispatchableHandle,
    messages: Messages,
}

impl TestContext {
    pub fn new() -> Self {
        Self::with_extensions(&[], &[])
    }

    /// Active en plus des extensions de l'instance et du device, par exemple pour ouvrir une fenêtre.
    pub fn with_extensions(instance: &[&CStr], device: &[&CStr]) -> Self {
        let (instance_extensions, device_extensions) = (instance, device);
        let global = super::load_vulkan();

        // Instance, avec les validation layers et l'extension qui transmet leurs messages.
        let application = VkApplicationInfo::default().application_name(c"tests oxydoras").api_version(VK_VERSION_1_3);
        let layers = [VkName::new(LAYER_KHRONOS_VALIDATION_NAME)];
        let mut extensions = vec![VkName::new(EXT_DEBUG_UTILS_NAME), VkName::new(VALIDATION_FEATURES_NAME)];
        extensions.extend(instance_extensions.iter().map(|name| VkName::new(name)));
        let mut checks = ValidationFeatures::synchronization();
        let info = VkInstanceCreateInfo::default().application_info(&application).set_enabled_layer_names(&layers).set_enabled_extension_names(&extensions).push_next(&mut checks);

        let mut instance = VkHandle::null();
        let result = unsafe { global.v1_0().vk_create_instance(&info, &mut instance) };
        assert_ne!(result, VkResult::VK_ERROR_LAYER_NOT_PRESENT, "installer les validation layers, voir oxydoras-ext-vulkan/tests/README.md");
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

        let info = VkCommandPoolCreateInfo::default().queue_family_index(family);
        let mut command_pool = VkNonDispatchableHandle::null();
        check(unsafe { vulkan.v1_0().vk_create_command_pool(&device, &info, &mut command_pool) }, "vkCreateCommandPool");

        Self { vulkan, instance, physical_device, device, queue, family, command_pool, messages }
    }

    /// Enregistre des commandes, les soumet et attend que le GPU ait fini.
    pub fn execute(&self, record: impl FnOnce(&VkHandle)) {
        let vk = self.vulkan.v1_0();

        let info = VkCommandBufferAllocateInfo::default().command_pool(self.command_pool).command_buffer_count(1);

        // Le command buffer est libéré avec le command pool, à la fin du test.
        let mut command_buffers = [VkHandle::null()];
        check(unsafe { vk.vk_allocate_command_buffers(&self.device, &info, &mut command_buffers) }, "vkAllocateCommandBuffers");
        let commands = &command_buffers[0];

        let info = VkCommandBufferBeginInfo::new(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT);
        check(unsafe { vk.vk_begin_command_buffer(commands, &info) }, "vkBeginCommandBuffer");
        record(commands);
        check(unsafe { vk.vk_end_command_buffer(commands) }, "vkEndCommandBuffer");

        let mut fence = VkNonDispatchableHandle::null();
        check(unsafe { vk.vk_create_fence(&self.device, &VkFenceCreateInfo::default(), &mut fence) }, "vkCreateFence");
        let submission = VkSubmitInfo::default().command_buffers(&command_buffers);
        check(unsafe { vk.vk_queue_submit(&self.queue, &[submission], fence) }, "vkQueueSubmit");
        check(unsafe { vk.vk_wait_for_fences(&self.device, &[fence], VkBool32::VK_TRUE, u64::MAX) }, "vkWaitForFences");
        unsafe { vk.vk_destroy_fence(&self.device, fence) };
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

    /// Renvoie les messages de validation reçus, et les oublie : ils ne feront pas échouer le test.
    ///
    /// Sert aux tests qui commettent une faute exprès.
    pub fn take_messages(&self) -> Vec<String> {
        self.messages.take()
    }
}

impl Drop for TestContext {
    fn drop(&mut self) {
        let vk = self.vulkan.v1_0();

        // Même en cas d'échec, il faut tout détruire.
        let _ = unsafe { vk.vk_device_wait_idle(&self.device) };
        unsafe {
            vk.vk_destroy_command_pool(&self.device, self.command_pool);
            vk.vk_destroy_device(&self.device);
        }
        self.messages.stop(&self.vulkan, &self.instance);
        unsafe { vk.vk_destroy_instance(&self.instance) };

        let messages = self.messages.take();

        // Si le test échoue déjà, une seconde panique arrêterait tout le programme.
        if std::thread::panicking() {
            messages.iter().for_each(|message| eprintln!("validation : {message}"));
        } else {
            assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
        }
    }
}
