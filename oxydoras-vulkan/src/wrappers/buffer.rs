use std::fmt::Debug;
use std::ptr;
use std::sync::Arc;
use oxydoras_ext_vma::vma_functions::vmaCreateBuffer;
use oxydoras_ext_vma::vma_types::{VmaAllocation, VmaAllocationInfo};
use crate::binding::vk_vulkan_1_0::vk_buffer_create_info::VkBufferCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkBufferUsageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::allocation::{MemoryAccess, RawAllocation};
use crate::wrappers::allocator::RawAllocator;
use crate::wrappers::device::RawDevice;
use crate::wrappers::device_memory::RawDeviceMemory;

#[derive(Debug, Clone, Copy)]
pub struct RawBufferDescription {
    pub size: u64,
    pub usage: VkBufferUsageFlags,
    /// Ne sert qu'à `with_allocator`. Avec `bind`, l'appelant choisit la mémoire.
    pub memory_access: MemoryAccess,
}

impl RawBufferDescription {
    pub fn new(size: u64, usage: VkBufferUsageFlags, memory_access: MemoryAccess) -> Self {
        Self { size, usage, memory_access }
    }
}

#[derive(Debug)]
pub struct RawBuffer {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,

    //Other informations
    pub(crate) size: VkDeviceSize,
    pub(crate) usage: VkBufferUsageFlags,

    /// Une `RawDeviceMemory` ou une `RawAllocation`, à ne rendre qu'après `vkDestroyBuffer`.
    memory: Option<Arc<dyn Debug>>,
    pub(crate) memory_requirements: VkMemoryRequirements,
}

impl RawBuffer {
    pub fn new(device: &Arc<RawDevice>, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
        let create_infos = RawBuffer::create_infos(buffer_description);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_buffer(&device.vk_handle, &create_infos, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        // SAFETY: le handle vient d'être créé, avec ce device.
        Ok(unsafe { RawBuffer::from_handle(device, vk_handle, buffer_description) })
    }

    /// Crée un buffer et sa mémoire. VMA la choisit selon l'usage et `memory_access`.
    ///
    /// Le buffer garde sa mémoire en vie. L'allocation renvoyée sert à la lire ou à y écrire.
    pub fn with_allocator(allocator: &Arc<RawAllocator>, buffer_description: &RawBufferDescription) -> Result<(Self, Arc<RawAllocation>), VkError> {
        let create_infos = RawBuffer::create_infos(buffer_description);
        let allocation_create_info = RawAllocation::create_info(buffer_description.memory_access);

        let (mut vk_handle, mut vma_handle, mut info) = (0, VmaAllocation::null(), VmaAllocationInfo::default());
        // SAFETY: l'allocateur est valide, et les descriptions ne contiennent que des données qui vivent jusqu'à la fin de l'appel.
        VkResult::from(unsafe { vmaCreateBuffer(allocator.handle(), ptr::from_ref(&create_infos).cast(), &allocation_create_info, &mut vk_handle, &mut vma_handle, &mut info) }).into_result()?;

        // SAFETY: les deux handles viennent d'être créés, avec cet allocateur et son device. `memory` retient l'allocation jusqu'après la destruction dans `Drop`.
        let (mut raw_buffer, allocation) = unsafe { (RawBuffer::from_handle(allocator.device(), vk_handle.into(), buffer_description), Arc::new(RawAllocation::from_vma(allocator, vma_handle, &info, buffer_description.memory_access))) };
        raw_buffer.memory = Some(allocation.clone());
        Ok((raw_buffer, allocation))
    }

    /// # Safety
    /// `vk_handle` vient d'être créé avec `device` et cette description, et n'appartient à personne d'autre.
    unsafe fn from_handle(device: &Arc<RawDevice>, vk_handle: VkNonDispatchableHandle, buffer_description: &RawBufferDescription) -> Self {
        let memory_requirements = RawBuffer::get_memory_requirements(device, vk_handle);

        Self {
            vk_handle,
            device: Arc::clone(device),
            size: buffer_description.size,
            usage: buffer_description.usage,
            memory: None,
            memory_requirements,
        }
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawBuffer {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new` ou de `with_allocator`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_buffer(&self.device.vk_handle, self.vk_handle) };
    }
}

impl RawBuffer {
    /// La taille demandée à la création. La mémoire réservée peut être plus grande : voir `memory_requirements`.
    pub fn size(&self) -> VkDeviceSize {
        self.size
    }

    pub fn usage(&self) -> VkBufferUsageFlags {
        self.usage
    }

    pub fn memory_requirements(&self) -> &VkMemoryRequirements {
        &self.memory_requirements
    }

    /// Associe le buffer à la mémoire, à partir de `offset` (en octets), et la garde en vie autant que le buffer. Vulkan n'autorise
    /// qu'un seul appel.
    ///
    /// Plusieurs ressources peuvent partager une mémoire : à l'appelant de vérifier qu'elles ne se chevauchent pas.
    pub fn bind(&mut self, memory: &Arc<RawDeviceMemory>, offset: VkDeviceSize) -> Result<(), VkError> {
        if self.memory.is_some() {
            return Err(VkError::BufferAlreadyBound);
        }
        memory.check_offset(offset, &self.memory_requirements)?;

        // SAFETY: le buffer n'a pas encore de mémoire, et `offset` convient, vérifiés au-dessus. Le type de `memory` revient à l'appelant : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_bind_buffer_memory(&self.device.vk_handle, self.vk_handle, memory.handle(), offset) }.into_result()?;
        self.memory = Some(memory.clone());
        Ok(())
    }
}

//Private
impl RawBuffer {
    fn create_infos(description: &RawBufferDescription) -> VkBufferCreateInfo<'static> {
        // `EXCLUSIVE` par défaut : une seule famille de queues se sert du buffer.
        VkBufferCreateInfo::default().size(description.size).usage(description.usage)
    }

    fn get_memory_requirements(device: &RawDevice, vk_handle: VkNonDispatchableHandle) -> VkMemoryRequirements {
        let mut memory_requirements = VkMemoryRequirements::default();
        // SAFETY: le handle vient d'être créé, avec ce device.
        unsafe { device.vulkan().v1_0().vk_get_buffer_memory_requirements(&device.vk_handle, vk_handle, &mut memory_requirements) };
        memory_requirements
    }
}
