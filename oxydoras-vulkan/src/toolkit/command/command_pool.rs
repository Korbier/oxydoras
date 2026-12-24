use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use crate::errors::vk_error::VkError;
use crate::toolkit::command::command_buffer::CommandBuffer;
use crate::toolkit::context::device::Device;
use crate::wrappers::{RawCommandPool, RawCommandPoolDescription};

#[derive(Debug, Clone, Copy)]
pub struct CommandPoolDescription {
    pub queue_family_index: u32,
}

impl CommandPoolDescription {
    pub fn new(queue_family_index: u32) -> Self {
        Self { queue_family_index }
    }
}

/// Fournit des command buffers, et reprend leur place quand ils sont détruits. Chacun garde le pool en vie : le détruire en premier ne pose pas de problème.
#[derive(Debug)]
pub struct CommandPool {
    raw_command_pool: Arc<RawCommandPool>,
}

impl CommandPool {
    pub fn new(device: &Device, description: &CommandPoolDescription) -> Result<Self, VkError> {
        let raw_command_pool = RawCommandPool::new(device.raw(), &RawCommandPoolDescription { queue_family_index: description.queue_family_index })?;
        Ok(Self { raw_command_pool: Arc::new(raw_command_pool) })
    }

    pub fn raw_command_pool(&self) -> &Arc<RawCommandPool> {
        &self.raw_command_pool
    }
}

impl CommandPool {
    pub fn allocate_command_buffers(&self, level: VkCommandBufferLevel, count: u32) -> Result<Vec<CommandBuffer>, VkError> {
        Ok(self.raw_command_pool.allocate_command_buffers(level, count)?.into_iter().map(CommandBuffer::new).collect())
    }

    pub fn allocate_command_buffer(&self, level: VkCommandBufferLevel) -> Result<CommandBuffer, VkError> {
        Ok(CommandBuffer::new(self.raw_command_pool.allocate_command_buffer(level)?))
    }
}
