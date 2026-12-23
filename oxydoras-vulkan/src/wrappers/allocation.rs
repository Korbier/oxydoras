use std::cell::Cell;
use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;
use oxydoras_ext_vma::vma_functions::{vmaAllocateMemoryForBuffer, vmaAllocateMemoryForImage, vmaBindBufferMemory, vmaBindImageMemory, vmaFreeMemory, vmaMapMemory, vmaUnmapMemory};
use oxydoras_ext_vma::vma_types::{VmaAllocation, VmaAllocationCreateInfo, VmaAllocationInfo};
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::allocator::RawAllocator;

/// Une portion de mémoire donnée par `RawAllocator`, pour un seul buffer ou une seule image. Elle redevient libre dans `Drop`.
///
/// Créée par `RawBuffer::allocate` et `RawImage::allocate`.
#[derive(Debug)]
pub struct RawAllocation {
    vma_handle: VmaAllocation,
    allocator: Arc<RawAllocator>,

    device_memory: VkNonDispatchableHandle,
    offset: VkDeviceSize,
    size: VkDeviceSize,
    memory_properties: VkMemoryPropertyFlags,

    /// L'adresse donnée par `map`, nulle avant le premier appel.
    data: Cell<*mut c_void>,
}

/// La ressource qui reçoit la mémoire.
#[derive(Debug, Clone, Copy)]
pub(crate) enum AllocationTarget {
    Buffer(VkNonDispatchableHandle),
    Image(VkNonDispatchableHandle),
}

impl RawAllocation {
    /// Réserve la mémoire et l'associe à la ressource.
    ///
    /// # Safety
    /// La ressource est valide, vient du même device, et n'a pas encore de mémoire. Elle doit être détruite avant l'allocation.
    pub(crate) unsafe fn new(allocator: &Arc<RawAllocator>, target: AllocationTarget, requirements: &VkMemoryRequirements, properties: VkMemoryPropertyFlags) -> Result<Self, VkError> {
        let create_info = VmaAllocationCreateInfo { required_flags: properties.bits(), ..Default::default() };
        let (mut vma_handle, mut info) = (VmaAllocation::null(), VmaAllocationInfo::default());

        // SAFETY: l'appelant garantit la ressource, et les pointeurs viennent de variables locales.
        let result = VkResult::from(unsafe {
            match target {
                AllocationTarget::Buffer(buffer) => vmaAllocateMemoryForBuffer(allocator.handle(), buffer.into(), &create_info, &mut vma_handle, &mut info),
                AllocationTarget::Image(image) => vmaAllocateMemoryForImage(allocator.handle(), image.into(), &create_info, &mut vma_handle, &mut info),
            }
        });
        if result == VkResult::VK_ERROR_FEATURE_NOT_PRESENT {
            // C'est ainsi que VMA dit qu'aucun type de mémoire ne convient.
            return Err(VkError::DeviceNoSuitableMemoryType { type_filter: requirements.memory_type_bits, properties });
        }
        result.into_result()?;

        // À partir d'ici, `Drop` libère la mémoire si la suite échoue.
        let allocation = Self {
            vma_handle,
            allocator: Arc::clone(allocator),
            device_memory: info.device_memory.into(),
            offset: info.offset,
            size: info.size,
            memory_properties: allocator.memory_properties().memory_types[info.memory_type as usize].property_flags,
            data: Cell::new(ptr::null_mut()),
        };

        // SAFETY: la mémoire vient d'être réservée pour cette ressource, qui n'en a pas encore, garanti par l'appelant.
        VkResult::from(unsafe {
            match target {
                AllocationTarget::Buffer(buffer) => vmaBindBufferMemory(allocator.handle(), vma_handle, buffer.into()),
                AllocationTarget::Image(image) => vmaBindImageMemory(allocator.handle(), vma_handle, image.into()),
            }
        })
        .into_result()?;

        Ok(allocation)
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

    /// Ce que sait faire le type de mémoire choisi : au moins ce qui était demandé.
    pub fn memory_properties(&self) -> VkMemoryPropertyFlags {
        self.memory_properties
    }

    /// Rend la portion accessible au CPU, jusqu'à sa libération, et renvoie son adresse. Sa mémoire doit être
    /// `HOST_VISIBLE`. Les appels suivants renvoient la même adresse.
    pub fn map(&self) -> Result<*mut c_void, VkError> {
        if !self.memory_properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            return Err(VkError::MemoryNotHostVisible);
        }
        if self.data.get().is_null() {
            let mut data = ptr::null_mut();
            // SAFETY: l'allocation est valide, et sa mémoire est `HOST_VISIBLE`, vérifié au-dessus. VMA gère le mapping du bloc, partagé avec d'autres.
            VkResult::from(unsafe { vmaMapMemory(self.allocator.handle(), self.vma_handle, &mut data) }).into_result()?;
            self.data.set(data);
        }
        Ok(self.data.get())
    }
}

impl Drop for RawAllocation {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. La ressource garde un `Arc` vers `self` : elle est déjà détruite.
        // VMA demande un `vmaUnmapMemory` par `vmaMapMemory`, et `map` n'en fait qu'un.
        unsafe {
            if !self.data.get().is_null() {
                vmaUnmapMemory(self.allocator.handle(), self.vma_handle);
            }
            vmaFreeMemory(self.allocator.handle(), self.vma_handle);
        }
    }
}
