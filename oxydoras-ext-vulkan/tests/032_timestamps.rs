//! Exemple : mesurer le temps du GPU avec le `TimestampPool` de toolkit. `008_timestamp.rs` fait la même chose avec le binding.

mod common;

use std::time::Duration;

use common::ToolkitContext;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::VkBufferUsageFlags;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::sync::fence::{Fence, FenceDescription};
use oxydoras_ext_vulkan::toolkit::timestamp_pool::TimestampPool;

#[test]
fn measures_the_same_work_every_frame() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let device = &context.device;
    if !TimestampPool::is_supported(device) {
        eprintln!("test ignoré : cette queue ne gère pas les timestamps");
        return Ok(());
    }

    let size = 16 * 1024 * 1024;
    let source = Buffer::new(device, &BufferDescription::new(size, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::Gpu)?;
    let destination = Buffer::new(device, &BufferDescription::new(size, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::Gpu)?;
    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(context.family))?;
    let commands = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    let finished = Fence::new(device, &FenceDescription::default())?;

    let timestamps = TimestampPool::new(device, 3)?;
    assert_eq!(timestamps.read()?, Some(Vec::new()), "rien n'a encore été mesuré");
    for _ in 0..2 {
        commands.begin()?;
        commands.reset_timestamps(&timestamps);
        commands.write_timestamp(&timestamps)?;
        commands.write_timestamp(&timestamps)?; // rien entre les deux
        commands.transfer_buffer_to_buffer(&source, &destination, &VkBufferCopy::full(size))?;
        commands.write_timestamp(&timestamps)?;
        assert!(matches!(commands.write_timestamp(&timestamps), Err(VkError::TimestampPoolFull { capacity: 3 })));
        commands.end()?;

        device.graphic_queue().submit(&SubmitDescription { command_buffers: &[&commands], ..Default::default() }, Some(&finished))?;
        finished.wait_for(u64::MAX)?;
        finished.reset()?;

        let times = timestamps.read()?.expect("le GPU a fini");
        assert_eq!((times.len(), times[0]), (3, Duration::ZERO));
        assert!(times[2] > times[1], "la copie doit prendre du temps : {times:?}");
    }
    Ok(())
}
