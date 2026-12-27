use bytemuck::NoUninit;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkAccessFlags, VkBufferCopy, VkBufferUsageFlags, VkPipelineStageFlags};
use tracing::trace;
use crate::rendering::gpu::range_allocator::RangeAllocator;
use crate::rendering::{FrameSlice, RenderFrame};

/// Une étape du GPU, et ce qu'elle fait de la mémoire.
pub(in crate::rendering) type Access = (VkPipelineStageFlags, VkAccessFlags);

const COPY_WRITE: Access = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
const COPY_READ: Access = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT);

/// Un buffer du GPU que se partagent des ressources de même sorte. Les places se comptent en éléments : des sommets, des indices, des matériaux.
#[derive(Debug)]
pub(in crate::rendering) struct SharedBuffer {
    pub(in crate::rendering) buffer: Buffer,
    usage: VkBufferUsageFlags,
    /// Qui le lit pour dessiner.
    read: Access,
    /// La taille d'un élément, en octets.
    stride: u64,
    pub(in crate::rendering) allocator: RangeAllocator,
}

impl SharedBuffer {
    pub(in crate::rendering) fn new(device: &Device, usage: VkBufferUsageFlags, read: Access, stride: usize, capacity: u32) -> Result<Self, VkError> {
        // `TRANSFER_SRC` : quand il est trop petit, son contenu est copié dans le suivant.
        let usage = usage | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT;
        let stride = stride as u64;
        Ok(Self {
            buffer: Buffer::new(device, &BufferDescription::new(u64::from(capacity) * stride, usage), MemoryAccess::Gpu)?,
            usage,
            read,
            stride,
            allocator: RangeAllocator::new(capacity),
        })
    }

    /// Agrandit le buffer si les nouvelles places le demandent, puis attend que plus personne ne s'en serve.
    pub(in crate::rendering) fn begin_copies(&mut self, frame: &RenderFrame, retired: &mut Vec<Buffer>) -> Result<(), VkError> {
        let commands = frame.commands;
        let needed = u64::from(self.allocator.capacity()) * self.stride;
        if needed > self.buffer.size() {
            let larger = Buffer::new(frame.staging.device, &BufferDescription::new(needed, self.usage), MemoryAccess::Gpu)?;
            trace!("Buffer partagé agrandi à {} Kio", needed / 1024);
            commands.buffer_barrier(&self.buffer, COPY_WRITE, COPY_READ);
            commands.transfer_buffer_to_buffer(&self.buffer, &larger, &VkBufferCopy { size: self.buffer.size(), ..Default::default() })?;
            retired.push(std::mem::replace(&mut self.buffer, larger));
        }
        // Les dessins des frames précédentes, et la copie juste au-dessus.
        commands.buffer_barrier(&self.buffer, (self.read.0 | COPY_WRITE.0, self.read.1 | COPY_WRITE.1), COPY_WRITE);
        Ok(())
    }

    /// Passe par le staging de la frame : le CPU ne peut pas toujours écrire dans la mémoire du GPU.
    pub(in crate::rendering) fn copy<T: NoUninit>(&self, frame: &RenderFrame, content: &[T], first: u32) -> Result<(), VkError> {
        let FrameSlice { buffer, offset, size } = frame.staging.push(content)?;
        frame.commands.transfer_buffer_to_buffer(buffer, &self.buffer, &VkBufferCopy { src_offset: offset, dst_offset: u64::from(first) * self.stride, size })
    }

    pub(in crate::rendering) fn end_copies(&self, commands: &CommandBuffer) {
        commands.buffer_barrier(&self.buffer, COPY_WRITE, self.read);
    }
}
