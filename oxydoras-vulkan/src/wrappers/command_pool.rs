use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkResult};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkCommandPoolCreateFlags};
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::command_buffer::RawCommandBuffer;
use crate::wrappers::device::RawDevice;

#[derive(Debug, Clone, Copy)]
pub struct RawCommandPoolDescription {
    pub queue_family_index: u32,
}

#[derive(Debug)]
pub struct RawCommandPool {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

impl RawCommandPool {
    pub fn new(device: &Arc<RawDevice>, description: &RawCommandPoolDescription) -> Result<Self, VkError> {
        let create_info = VkCommandPoolCreateInfo::default().queue_family_index(description.queue_family_index).flags(VkCommandPoolCreateFlags::VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_command_pool(&device.vk_handle, &create_info, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawCommandPool {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_command_pool(&self.device.vk_handle, self.vk_handle) };
    }
}

impl RawCommandPool {
    /// Un command buffer, qui garde le pool en vie : d'où le `Arc`.
    pub fn allocate_command_buffer(self: &Arc<Self>, level: VkCommandBufferLevel) -> Result<RawCommandBuffer, VkError> {
        self.allocate_command_buffers(level, 1)?.pop().ok_or(VkError::CommandPoolNoBufferCreated)
    }

    pub fn allocate_command_buffers(self: &Arc<Self>, level: VkCommandBufferLevel, command_buffer_count: u32) -> Result<Vec<RawCommandBuffer>, VkError> {
        // Vulkan interdit d'en demander zéro.
        if command_buffer_count == 0 {
            return Ok(Vec::new());
        }

        let command_buffers = &mut vec![VkHandle::default(); command_buffer_count as usize];

        let allocate_info = VkCommandBufferAllocateInfo::default().command_pool(self.vk_handle).level(level).command_buffer_count(command_buffer_count);

        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { self.device.vulkan().v1_0().vk_allocate_command_buffers(&self.device.vk_handle, &allocate_info, command_buffers) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(command_buffers.iter().map(|handle| RawCommandBuffer::from_handle(self, *handle)).collect())
    }
}
