use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkResult};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkCommandPoolCreateFlags};
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::command_buffer::CommandBuffer;
use crate::wrappers::device::Device;

#[derive(Debug, Clone, Copy)]
pub struct CommandPoolDescription {
    pub queue_family_index: u32,
}

#[derive(Debug, Default)]
pub struct CommandPool {
    pub(crate) vk_handle: VkNonDispatchableHandle,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
///
/// destroy(...)
///     Releases the Vulkan resource.
impl CommandPool {

    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device, description: &CommandPoolDescription ) -> Result<Self, VkError> {

        let mut command_pool = CommandPool::default();

        let create_info = VkCommandPoolCreateInfo {
            queue_family_index: description.queue_family_index,
            flags: VkCommandPoolCreateFlags::VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT,
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_command_pool(&vk_device.vk_handle, &create_info, &mut command_pool.vk_handle);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(command_pool)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &Device, ) {
        vk_vulkan.vk_vulkan_1_0.vk_destroy_command_pool(&vk_device.vk_handle, self.vk_handle);
    }

}

impl CommandPool {

    pub fn allocate_command_buffer(&self, vk_vulkan: &VkVulkan, vk_device: &Device, level: VkCommandBufferLevel) -> Result<CommandBuffer, VkError> {
        self.allocate_command_buffers(vk_vulkan, vk_device, level, 1)?
            .pop()
            .ok_or(VkError::CommandPoolNoBufferCreated)
    }

    pub fn allocate_command_buffers(&self, vk_vulkan: &VkVulkan, vk_device: &Device, level: VkCommandBufferLevel, command_buffer_count: u32) -> Result<Vec<CommandBuffer>, VkError>  {

        let command_buffers = &mut vec![VkHandle::default(); command_buffer_count as usize];

        let allocate_info = VkCommandBufferAllocateInfo {
            command_pool: self.vk_handle.raw_ptr(),
            level,
            command_buffer_count,
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_allocate_command_buffers(&vk_device.vk_handle, &allocate_info, command_buffers,);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(command_buffers.iter().map(|handle| CommandBuffer::from_handle(*handle)).collect())

    }

}
