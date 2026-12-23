use std::cell::Cell;
use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryMapFlags;
use crate::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

/// Le choix du type de mémoire revient à l'appelant, voir `PhysicalDevice::find_memory_type` dans toolkit.
#[derive(Debug, Clone, Copy)]
pub struct RawDeviceMemoryDescription {
    pub size: VkDeviceSize,
    pub memory_type_index: u32,
}

#[derive(Debug)]
pub struct RawDeviceMemory {
    device: Arc<RawDevice>,
    vk_handle: VkNonDispatchableHandle,
    size: VkDeviceSize,

    /// L'adresse donnée par `map`, nulle avant le premier appel.
    data: Cell<*mut c_void>,
}

impl RawDeviceMemory {
    pub fn new(device: &Arc<RawDevice>, description: &RawDeviceMemoryDescription) -> Result<Self, VkError> {
        let allocate_info = VkMemoryAllocateInfo::default().allocation_size(description.size).memory_type_index(description.memory_type_index);

        let mut vk_handle = VkNonDispatchableHandle::null();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_allocate_memory(&device.vk_handle, &allocate_info, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { device: Arc::clone(device), vk_handle, size: description.size, data: Cell::new(ptr::null_mut()) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn size(&self) -> VkDeviceSize {
        self.size
    }

    /// Rend toute la mémoire accessible au CPU, jusqu'à sa libération, et renvoie son adresse. Elle doit être `HOST_VISIBLE`.
    ///
    /// Vulkan n'accepte qu'un mapping par mémoire : les appels suivants renvoient la même adresse. Les ressources qui se
    /// partagent cette mémoire peuvent donc toutes appeler `map`.
    pub fn map(&self) -> Result<*mut c_void, VkError> {
        if self.data.get().is_null() {
            let mut data = ptr::null_mut();
            // SAFETY: la mémoire n'est pas encore mappée, vérifié au-dessus, et fait `size` octets. `HOST_VISIBLE` revient à l'appelant : voir `wrappers`.
            unsafe { self.device.vulkan().v1_0().vk_map_memory(&self.device.vk_handle, self.vk_handle, 0, self.size, VkMemoryMapFlags::default(), &mut data) }.into_result()?;
            self.data.set(data);
        }
        Ok(self.data.get())
    }

    /// Une ressource qui a ces besoins peut-elle commencer à `offset` ?
    pub(crate) fn check_offset(&self, offset: VkDeviceSize, requirements: &VkMemoryRequirements) -> Result<(), VkError> {
        let VkMemoryRequirements { size, alignment, .. } = *requirements;
        if offset.is_multiple_of(alignment) && offset.checked_add(size).is_some_and(|end| end <= self.size) {
            Ok(())
        } else {
            Err(VkError::MemoryInvalidOffset { offset, size, alignment, memory_size: self.size })
        }
    }
}

impl Drop for RawDeviceMemory {
    fn drop(&mut self) {
        // Libérer la mémoire met aussi fin au mapping.
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_free_memory(&self.device.vk_handle, self.vk_handle) };
    }
}
