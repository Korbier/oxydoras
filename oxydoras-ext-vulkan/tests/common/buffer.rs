use std::ffi::c_void;

use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_buffer_create_info::VkBufferCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkMemoryMapFlags, VkMemoryPropertyFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkMemoryRequirements;

use super::{TestContext, check};

/// Un buffer que le CPU peut lire et écrire directement.
pub struct Buffer {
    pub handle: VkNonDispatchableHandle,
    pub size: u64,
    memory: VkNonDispatchableHandle,
    data: *mut c_void,
}

impl Buffer {
    pub fn new(context: &TestContext, size: u64, usage: VkBufferUsageFlags) -> Self {
        let vk = context.vulkan.v1_0();
        let device = &context.device;

        // Vulkan sépare la ressource de sa mémoire : créer, demander les besoins, allouer, associer.
        let info = VkBufferCreateInfo::default().size(size).usage(usage);
        let mut handle = VkNonDispatchableHandle::null();
        check(unsafe { vk.vk_create_buffer(device, &info, &mut handle) }, "vkCreateBuffer");
        let mut requirements = VkMemoryRequirements::default();
        unsafe { vk.vk_get_buffer_memory_requirements(device, handle, &mut requirements) };

        // HOST_VISIBLE : accessible au CPU. HOST_COHERENT : sans vider les caches à la main.
        let memory = context.allocate(&requirements, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
        check(unsafe { vk.vk_bind_buffer_memory(device, handle, memory, 0) }, "vkBindBufferMemory");

        let mut data = std::ptr::null_mut();
        check(unsafe { vk.vk_map_memory(device, memory, 0, size, VkMemoryMapFlags::empty(), &mut data) }, "vkMapMemory");
        Self { handle, size, memory, data }
    }

    /// Écrit des valeurs au début du buffer. `T` ne doit pas contenir d'octets de remplissage.
    pub fn write<T: Copy>(&self, values: &[T]) {
        assert!(size_of_val(values) as u64 <= self.size, "le buffer est trop petit");

        // SAFETY: la taille est vérifiée, et la mémoire reste mappée jusqu'à `destroy`.
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr().cast::<u8>(), self.data.cast(), size_of_val(values)) }
    }

    /// Copie le contenu du buffer. À appeler quand le GPU a fini d'y écrire.
    pub fn read(&self) -> Vec<u8> {
        // SAFETY: toute la taille est mappée, et n'importe quel octet est un `u8` valide.
        unsafe { std::slice::from_raw_parts(self.data.cast::<u8>(), self.size as usize) }.to_vec()
    }

    pub fn destroy(self, context: &TestContext) {
        let vk = context.vulkan.v1_0();
        unsafe { vk.vk_destroy_buffer(&context.device, self.handle) };
        unsafe { vk.vk_free_memory(&context.device, self.memory) }; // libérer la mémoire met aussi fin au mapping
    }
}
