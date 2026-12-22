use std::ffi::c_void;

use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_buffer_create_info::VkBufferCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkMemoryMapFlags, VkMemoryPropertyFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkMemoryRequirements;

use super::{Contexte, verifier};

/// Un buffer que le CPU peut lire et écrire directement.
pub struct Buffer {
    pub handle: VkNonDispatchableHandle,
    pub taille: u64,
    memoire: VkNonDispatchableHandle,
    donnees: *mut c_void,
}

impl Buffer {
    pub fn new(contexte: &Contexte, taille: u64, usage: VkBufferUsageFlags) -> Self {
        let vk = contexte.vulkan.v1_0();
        let device = &contexte.device;

        // Vulkan sépare la ressource de sa mémoire : créer, demander les besoins, allouer, associer.
        let info = VkBufferCreateInfo::default().size(taille).usage(usage);
        let mut handle = VkNonDispatchableHandle::null();
        verifier(vk.vk_create_buffer(device, &info, &mut handle), "vkCreateBuffer");
        let mut besoins = VkMemoryRequirements::default();
        vk.vk_get_buffer_memory_requirements(device, handle, &mut besoins);
        // HOST_VISIBLE : accessible au CPU. HOST_COHERENT : sans vider les caches à la main.
        let memoire = contexte.allouer(
            &besoins,
            VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
                | VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
        );
        verifier(vk.vk_bind_buffer_memory(device, handle, memoire, 0), "vkBindBufferMemory");

        let mut donnees = std::ptr::null_mut();
        verifier(
            vk.vk_map_memory(device, memoire, 0, taille, VkMemoryMapFlags::empty(), &mut donnees),
            "vkMapMemory",
        );
        Self { handle, taille, memoire, donnees }
    }

    /// Écrit des valeurs au début du buffer. `T` ne doit pas contenir d'octets de remplissage.
    pub fn ecrire<T: Copy>(&self, valeurs: &[T]) {
        assert!(size_of_val(valeurs) as u64 <= self.taille, "le buffer est trop petit");
        // SAFETY: la taille est vérifiée, et la mémoire reste mappée jusqu'à `detruire`.
        unsafe {
            std::ptr::copy_nonoverlapping(valeurs.as_ptr().cast::<u8>(), self.donnees.cast(), size_of_val(valeurs))
        }
    }

    /// Copie le contenu du buffer. À appeler quand le GPU a fini d'y écrire.
    pub fn lire(&self) -> Vec<u8> {
        // SAFETY: toute la taille est mappée, et n'importe quel octet est un `u8` valide.
        unsafe { std::slice::from_raw_parts(self.donnees.cast::<u8>(), self.taille as usize) }.to_vec()
    }

    pub fn detruire(self, contexte: &Contexte) {
        let vk = contexte.vulkan.v1_0();
        vk.vk_destroy_buffer(&contexte.device, self.handle);
        vk.vk_free_memory(&contexte.device, self.memoire); // libérer la mémoire met aussi fin au mapping
    }
}
