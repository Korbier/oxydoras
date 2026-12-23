use std::cell::Cell;
use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;
use oxydoras_ext_vma::vma_flags::{VmaAllocationCreateFlags, VmaMemoryUsage};
use oxydoras_ext_vma::vma_functions::{vmaFreeMemory, vmaMapMemory, vmaUnmapMemory};
use oxydoras_ext_vma::vma_types::{VmaAllocation, VmaAllocationCreateInfo, VmaAllocationInfo};
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
use crate::errors::vk_error::VkError;
use crate::wrappers::allocator::RawAllocator;

/// Qui accède à la mémoire d'un buffer ou d'une image. VMA en déduit, avec l'usage de la ressource, la mémoire qui convient.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MemoryAccess {
    /// Seulement le GPU : la mémoire la plus rapide pour lui. Pour la remplir, passer par une copie.
    #[default]
    Gpu,
    /// Le CPU écrit, dans l'ordre et sans relire, car lire cette mémoire peut être très lent. Pour les données qui changent à
    /// chaque image, et pour les copies vers le GPU.
    CpuWrite,
    /// Le CPU lit, par exemple un résultat du GPU. Il peut aussi écrire.
    CpuRead,
}

/// Une portion de mémoire donnée par `RawAllocator`, pour un seul buffer ou une seule image. Elle redevient libre dans `Drop`.
///
/// Créée par `RawBuffer::with_allocator` et `RawImage::with_allocator`.
#[derive(Debug)]
pub struct RawAllocation {
    vma_handle: VmaAllocation,
    allocator: Arc<RawAllocator>,

    device_memory: VkNonDispatchableHandle,
    offset: VkDeviceSize,
    size: VkDeviceSize,
    memory_properties: VkMemoryPropertyFlags,
    memory_access: MemoryAccess,

    /// L'adresse donnée par `map`, nulle avant le premier appel.
    data: Cell<*mut c_void>,
}

impl RawAllocation {
    /// Ce qu'il faut demander à VMA pour cet accès. Il choisit lui-même la mémoire, selon l'usage de la ressource.
    pub(crate) fn create_info(memory_access: MemoryAccess) -> VmaAllocationCreateInfo {
        let flags = match memory_access {
            MemoryAccess::Gpu => VmaAllocationCreateFlags::empty(),
            MemoryAccess::CpuWrite => VmaAllocationCreateFlags::VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT,
            MemoryAccess::CpuRead => VmaAllocationCreateFlags::VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT,
        };
        // Avec `HOST_COHERENT`, le CPU et le GPU voient leurs écritures sans `vkFlushMappedMemoryRanges` ni
        // `vkInvalidateMappedMemoryRanges`. Vulkan garantit qu'une mémoire `HOST_VISIBLE` et `HOST_COHERENT` existe.
        let required_flags = match memory_access {
            MemoryAccess::Gpu => VkMemoryPropertyFlags::empty(),
            MemoryAccess::CpuWrite | MemoryAccess::CpuRead => VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
        };

        VmaAllocationCreateInfo {
            flags,
            usage: VmaMemoryUsage::VMA_MEMORY_USAGE_AUTO,
            required_flags: required_flags.bits(),
            ..Default::default()
        }
    }

    /// # Safety
    /// `vma_handle` et `info` viennent d'être donnés par `allocator`, avec `create_info(memory_access)`. La ressource doit être
    /// détruite avant l'allocation.
    pub(crate) unsafe fn from_vma(allocator: &Arc<RawAllocator>, vma_handle: VmaAllocation, info: &VmaAllocationInfo, memory_access: MemoryAccess) -> Self {
        Self {
            vma_handle,
            allocator: Arc::clone(allocator),
            device_memory: info.device_memory.into(),
            offset: info.offset,
            size: info.size,
            memory_properties: allocator.memory_properties().memory_types[info.memory_type as usize].property_flags,
            memory_access,
            data: Cell::new(ptr::null_mut()),
        }
    }

    pub fn handle(&self) -> VmaAllocation {
        self.vma_handle
    }

    /// Le bloc de mémoire, partagé avec d'autres ressources. Celle-ci n'en occupe que `size` octets, à partir de `offset`.
    pub fn device_memory(&self) -> VkNonDispatchableHandle {
        self.device_memory
    }

    /// Le début de la portion dans `device_memory`, en octets.
    pub fn offset(&self) -> VkDeviceSize {
        self.offset
    }

    pub fn size(&self) -> VkDeviceSize {
        self.size
    }

    pub fn memory_access(&self) -> MemoryAccess {
        self.memory_access
    }

    /// Les propriétés de la mémoire que VMA a choisie.
    pub fn memory_properties(&self) -> VkMemoryPropertyFlags {
        self.memory_properties
    }

    /// Rend la portion accessible au CPU, jusqu'à sa libération, et renvoie son adresse. Il faut l'accès
    /// `CpuWrite` ou `CpuRead`. Les appels suivants renvoient la même adresse.
    pub fn map(&self) -> Result<*mut c_void, VkError> {
        if self.memory_access == MemoryAccess::Gpu {
            return Err(VkError::AllocationReservedToGpu);
        }
        if self.data.get().is_null() {
            let mut data = ptr::null_mut();
            // SAFETY: l'allocation est valide, et créée pour l'accès du CPU, vérifié au-dessus. VMA gère le mapping du bloc, partagé avec d'autres.
            VkResult::from(unsafe { vmaMapMemory(self.allocator.handle(), self.vma_handle, &mut data) }).into_result()?;
            self.data.set(data);
        }
        Ok(self.data.get())
    }
}

impl Drop for RawAllocation {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `from_vma`, et `Drop` ne passe qu'une fois. La ressource garde un `Arc` vers `self` : elle est déjà détruite.
        // VMA demande un `vmaUnmapMemory` par `vmaMapMemory`, et `map` n'en fait qu'un.
        unsafe {
            if !self.data.get().is_null() {
                vmaUnmapMemory(self.allocator.handle(), self.vma_handle);
            }
            vmaFreeMemory(self.allocator.handle(), self.vma_handle);
        }
    }
}
