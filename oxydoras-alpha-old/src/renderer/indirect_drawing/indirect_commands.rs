use std::sync::Arc;
use oxydoras_core::common::error::CoreError;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_draw_indexed_indirect_command::VkDrawIndexedIndirectCommand;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::engine::buffer::buffer_utils::BufferUtils;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::wrappers::buffer::Buffer;

pub struct IndirectCommands {
    context: Arc<VulkanContext>,
    pub (crate) buffer: Buffer,
    pub (crate) commands: Vec<VkDrawIndexedIndirectCommand>
}

impl IndirectCommands {

    pub fn new(vulkan_context: Arc<VulkanContext>, command_capacity: usize) -> Result<IndirectCommands, CoreError>  {

        Ok(IndirectCommands {
            context: vulkan_context.clone(),
            buffer: IndirectCommands::create_buffer(vulkan_context.clone(), command_capacity)?,
            commands: Vec::new()
        })

    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn clear(&mut self) {
        self.commands.clear()
    }

    pub fn push(&mut self, command: VkDrawIndexedIndirectCommand) {
        self.commands.push(command);
    }

    pub fn write(&mut self) -> Result<(), CoreError> {
        self.ensure_capacity(self.context.clone(), self.commands.len())?;
        self.buffer.write(self.commands.as_slice()).map_err(CoreError::VulkanError)
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.buffer.handle()
    }

    fn ensure_capacity(&mut self, vulkan_context: Arc<VulkanContext>, required_count: usize,) -> Result<(), CoreError> {

        let required_size = size_of::<VkDrawIndexedIndirectCommand>().checked_mul(required_count).and_then(|size| u64::try_from(size).ok()).ok_or_else(|| CoreError::GenericError("Indirect command buffer size overflow".into()))?;

        if self.buffer.requested_size() >= required_size {
            return Ok(());
        }

        let capacity = required_count.checked_next_power_of_two().ok_or_else(|| CoreError::GenericError("Indirect command buffer capacity overflow".into()))?;
        let new_buffer = IndirectCommands::create_buffer(vulkan_context.clone(), capacity)?;
        let old_buffer = std::mem::replace(&mut self.buffer, new_buffer,);

        old_buffer.destroy(vulkan_context.vulkan(), vulkan_context.device());

        Ok(())
    }

    pub fn destroy(&mut self) {
        self.buffer.destroy(self.context.vulkan(), self.context.device());
    }

}

impl IndirectCommands {

    fn create_buffer(vulkan_context: Arc<VulkanContext>, command_capacity: usize) -> Result<Buffer, CoreError> {

        let byte_size = size_of::<VkDrawIndexedIndirectCommand>()
            .checked_mul(command_capacity)
            .and_then(|size| u64::try_from(size).ok())
            .ok_or_else(|| CoreError::GenericError("Indirect command buffer size overflow".into()))?;

        let mut buffer = BufferUtils::indirect_command(vulkan_context.vulkan(), vulkan_context.device(), byte_size)?;

        if let Err(error) = buffer.allocate(vulkan_context.vulkan(), vulkan_context.physical_device(), vulkan_context.device(),) {
            buffer.destroy(vulkan_context.vulkan(), vulkan_context.device());
            return Err(CoreError::VulkanError(error));
        }

        Ok(buffer)

    }


}