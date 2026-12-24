use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use crate::engine::vulkan_context::VulkanContext;
use crate::errors::vk_error::VkError;
use crate::engine::command::managed_command_buffer::ManagedCommandBuffer;
use crate::wrappers::command_pool::{CommandPool, CommandPoolDescription};

#[derive(Debug, Clone, Copy)]
pub struct CommandPoolDescription {
    pub queue_family_index: u32,
}

impl CommandPoolDescription {

    pub fn new(queue_family_index: u32) -> Self {
        Self {
            queue_family_index
        }
    }

}

#[derive(Debug)]
pub struct CommandPool {
    context: Arc<VulkanContext>,
    command_pool: CommandPool,
}

impl CommandPool {

    pub fn new(context: Arc<VulkanContext>, description: CommandPoolDescription) -> Result<Self, VkError> {

        let command_pool = CommandPool::new(&context.vulkan(), &context.device(), &CommandPoolDescription {
            queue_family_index: description.queue_family_index
        })?;

        Ok(Self {
            context: context.clone(),
            command_pool,
        })

    }

    pub fn command_pool(&self) -> &CommandPool {
        &self.command_pool
    }

    pub fn destroy(&self) {
        self.command_pool.destroy(&self.context.vulkan(), &self.context.device());
    }

}

impl CommandPool {

    pub fn allocate_command_buffers(&self, level: VkCommandBufferLevel, count: u32) -> Result<Vec<CommandBuffer>, VkError> {
        let buffers = self.command_pool.allocate_command_buffers(&self.context.vulkan(), &self.context.device(), level,count)?;
        buffers.into_iter().map(|buffer| CommandBuffer::new(self.context.clone(), buffer)).collect::<Result<Vec<CommandBuffer>, VkError>>()
    }

    pub fn allocate_command_buffer(&self, level: VkCommandBufferLevel) -> Result<CommandBuffer, VkError> {
        CommandBuffer::new(self.context.clone(), self.command_pool.allocate_command_buffer(&self.context.vulkan(), &self.context.device(), level)?)
    }

}