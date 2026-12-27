//! Exemple : envoyer des command buffers au GPU avec la `Queue` de toolkit, puis savoir quand il a fini.
//!
//! `023_layouts.rs` montre l'envoi d'une frame, entre l'acquisition d'une image du swapchain et sa présentation.

mod common;

use common::ToolkitContext;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkPipelineStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::sync::fence::{Fence, FenceDescription};
use oxydoras_ext_vulkan::toolkit::sync::semaphore::Semaphore;

const COPY: VkPipelineStageFlags = VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT;
const DATA: [u8; 4] = [1, 2, 3, 4];

/// Trois buffers, et deux command buffers : le premier copie `source` vers `middle`, le second `middle` vers `destination`.
struct Relay {
    _source: Buffer,
    _middle: Buffer,
    destination: Buffer,
    commands: Vec<CommandBuffer>,
}

impl Relay {
    fn new(context: &ToolkitContext) -> Result<Self, VkError> {
        let create = |usage, access| Buffer::new(&context.device, &BufferDescription::new(DATA.len() as u64, usage), access);
        let mut source = create(VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT, MemoryAccess::CpuWrite)?;
        source.map_and_write(&DATA)?;
        let middle = create(VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT, MemoryAccess::Gpu)?;
        let mut destination = create(VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT, MemoryAccess::CpuRead)?;
        destination.map()?;

        let command_pool = CommandPool::new(&context.device, &CommandPoolDescription::new(context.family))?;
        let commands = command_pool.allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, 2)?;
        let whole = VkBufferCopy::full(DATA.len() as u64);

        commands[0].begin()?;
        commands[0].transfer_buffer_to_buffer(&source, &middle, &whole)?;
        commands[0].buffer_barrier(&middle, (COPY, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT), (COPY, VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT));
        commands[0].end()?;

        commands[1].begin()?;
        commands[1].transfer_buffer_to_buffer(&middle, &destination, &whole)?;
        commands[1].buffer_barrier(&destination, (COPY, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT), (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT));
        commands[1].end()?;

        Ok(Self { _source: source, _middle: middle, destination, commands })
    }
}

#[test]
fn submits_several_command_buffers_at_once() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let relay = Relay::new(&context)?;
    let finished = Fence::new(&context.device, &FenceDescription::default())?;

    // La barrière à la fin du premier vaut aussi pour le second.
    let submission = SubmitDescription { command_buffers: &[&relay.commands[0], &relay.commands[1]], ..Default::default() };
    context.device.graphic_queue().submit(&submission, Some(&finished))?;

    // L'envoi n'attend pas : la fence dit quand le GPU a fini.
    assert!(finished.wait_for(u64::MAX)?);
    assert_eq!(relay.destination.read()?, DATA);
    Ok(())
}

#[test]
fn chains_two_submissions_with_a_semaphore() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let relay = Relay::new(&context)?;
    let first_done = Semaphore::new(&context.device)?;
    let queue = context.device.graphic_queue();

    queue.submit(&SubmitDescription { command_buffers: &[&relay.commands[0]], signal_semaphores: &[&first_done], ..Default::default() }, None)?;
    queue.submit(&SubmitDescription { command_buffers: &[&relay.commands[1]], wait_semaphores: &[(&first_done, COPY)], ..Default::default() }, None)?;

    // Sans fence, on peut attendre que la queue ait tout terminé.
    queue.wait_idle()?;
    assert_eq!(relay.destination.read()?, DATA);
    Ok(())
}
