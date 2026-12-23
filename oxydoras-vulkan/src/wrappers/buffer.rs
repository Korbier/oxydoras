use std::fmt::Debug;
use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_buffer_create_info::VkBufferCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkMemoryPropertyFlags};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::allocation::{AllocationTarget, RawAllocation};
use crate::wrappers::allocator::RawAllocator;
use crate::wrappers::device::RawDevice;
use crate::wrappers::device_memory::RawDeviceMemory;

#[derive(Debug, Clone, Copy)]
pub struct RawBufferDescription {
    pub size: u64,
    pub usage: VkBufferUsageFlags,
    pub memory_properties: VkMemoryPropertyFlags,
}

impl RawBufferDescription {
    pub fn new(size: u64, usage: VkBufferUsageFlags, memory_properties: VkMemoryPropertyFlags) -> Self {
        Self { size, usage, memory_properties }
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
    pub(crate) memory_properties: VkMemoryPropertyFlags,
}

impl RawBuffer {
    pub fn new(device: &Arc<RawDevice>, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
        // `EXCLUSIVE` par défaut : une seule famille de queues se sert du buffer.
        let create_infos = VkBufferCreateInfo::default().size(buffer_description.size).usage(buffer_description.usage);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_buffer(&device.vk_handle, &create_infos, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        let memory_requirements = RawBuffer::get_memory_requirements(device, vk_handle);

        Ok(Self {
            vk_handle,
            device: Arc::clone(device),
            size: buffer_description.size,
            usage: buffer_description.usage,
            memory: None,
            memory_requirements,
            memory_properties: buffer_description.memory_properties,
        })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawBuffer {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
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

    /// Demande à `allocator` une portion de mémoire qui a les propriétés de la description, et l'associe au buffer. Vulkan n'autorise
    /// qu'un seul appel, à `allocate` ou à `bind`.
    ///
    /// Le buffer garde la portion en vie. La valeur renvoyée sert à la lire ou à y écrire.
    pub fn allocate(&mut self, allocator: &Arc<RawAllocator>) -> Result<Arc<RawAllocation>, VkError> {
        if self.memory.is_some() {
            return Err(VkError::BufferAlreadyBound);
        }

        // SAFETY: le handle est valide, et n'a pas encore de mémoire, vérifié au-dessus. `memory` retient l'allocation jusqu'après la destruction dans `Drop`.
        let allocation = Arc::new(unsafe { RawAllocation::new(allocator, AllocationTarget::Buffer(self.vk_handle), &self.memory_requirements, self.memory_properties) }?);
        self.memory = Some(allocation.clone());
        Ok(allocation)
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
    fn get_memory_requirements(device: &RawDevice, vk_handle: VkNonDispatchableHandle) -> VkMemoryRequirements {
        let mut memory_requirements = VkMemoryRequirements::default();
        // SAFETY: le handle vient d'être créé, avec ce device.
        unsafe { device.vulkan().v1_0().vk_get_buffer_memory_requirements(&device.vk_handle, vk_handle, &mut memory_requirements) };
        memory_requirements
    }
}
