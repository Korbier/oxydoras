use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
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

        Ok(Self { device: Arc::clone(device), vk_handle })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawDeviceMemory {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_free_memory(&self.device.vk_handle, self.vk_handle) };
    }
}
