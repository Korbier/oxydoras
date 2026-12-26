use std::cell::Cell;
use std::sync::Arc;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkFormat, VkImageLayout, VkImageTiling, VkImageViewType, VkResult};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkCommandBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkMemoryPropertyFlags, VkPipelineStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent3D;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::command::managed_command_pool::{ManagedCommandPool, ManagedCommandPoolDescription};
use oxydoras_vulkan::engine::image::gpu_texture::GpuTexture;
use oxydoras_vulkan::engine::sync::managed_fence::ManagedFence;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::wrappers::buffer::{Buffer, BufferDescription};
use oxydoras_vulkan::wrappers::image::{Image, ImageDescription};
use oxydoras_vulkan::wrappers::image_view::{ImageView, ImageViewDescription};
use oxydoras_vulkan::wrappers::sampler::Sampler;
use crate::common::error::CoreError;
use crate::engine::services::asset_service::assets::texture::{Texture};
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource::TextureUsage;

#[derive(Debug)]
pub struct UploadContext {
    context: Arc<VulkanContext>,
    upload_command_pool: ManagedCommandPool,
    slots: Vec<UploadSlot>,
    next_slot: usize,
    active_slot: Option<usize>,
    next_batch_id: u64,
}

#[derive(Debug)]
struct UploadSlot {
    batch_id: u64,
    command_buffer: ManagedCommandBuffer,
    fence: ManagedFence,
    staging_buffers: Vec<Buffer>,
    staging_buffers_used: usize,
    retired_textures: Vec<GpuTexture>,
    in_flight: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct StagedBuffer {
    slot_index: usize,
    buffer_index: usize,
    size: u64,
}

impl UploadContext {

    pub fn new(vulkan_context: Arc<VulkanContext>) -> Result<Self, CoreError> {

        let queue_family = vulkan_context.physical_device_selection().queue_indices.graphics_family;
        let upload_command_pool = ManagedCommandPool::new(vulkan_context.clone(), ManagedCommandPoolDescription::new(queue_family)).map_err(|err| CoreError::VulkanError(err))?;
        let slot_count = vulkan_context.frames_in_flight().max(1) as usize;
        let command_buffers = match upload_command_pool
            .allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, slot_count as u32)
        {
            Ok(command_buffers) => command_buffers,
            Err(err) => {
                upload_command_pool.destroy();
                return Err(CoreError::VulkanError(err));
            }
        };
        let mut slots: Vec<UploadSlot> = Vec::with_capacity(slot_count);
        for command_buffer in command_buffers {
            let fence = match ManagedFence::unsignaled(vulkan_context.clone()) {
                Ok(fence) => fence,
                Err(err) => {
                    for slot in &slots {
                        slot.fence.destroy();
                    }
                    upload_command_pool.destroy();
                    return Err(CoreError::VulkanError(err));
                }
            };
            slots.push(UploadSlot {
                batch_id: 0,
                command_buffer,
                fence,
                staging_buffers: Vec::new(),
                staging_buffers_used: 0,
                retired_textures: Vec::new(),
                in_flight: false,
            });
        }

        Ok(Self {
            context: vulkan_context,
            upload_command_pool,
            slots,
            next_slot: 0,
            active_slot: None,
            next_batch_id: 0,
        })

    }

    pub fn destroy(&self) {
        let queue = self.context.device().graphic_queue();
        if let Err(err) = self.context.device().queue_wait_idle(self.context.vulkan(), &queue) {
            tracing::error!(error = %err, "Failed to wait for upload queue during shutdown");
        }
        for slot in &self.slots {
            for staging_buffer in &slot.staging_buffers {
                staging_buffer.destroy(self.context.vulkan(), self.context.device());
            }
            for texture in &slot.retired_textures {
                texture.destroy(self.context.clone());
            }
            slot.fence.destroy();
        }
        self.upload_command_pool.destroy();
    }

}

impl UploadContext {

    pub fn collect_completed(&mut self) -> Result<(), CoreError> {
        let vulkan = self.context.vulkan();
        let device = self.context.device();
        for slot in &mut self.slots {
            if !slot.in_flight {
                continue;
            }
            match slot.fence.fence().wait_for(vulkan, device, true, 0) {
                Ok(()) => {
                    for texture in slot.retired_textures.drain(..) {
                        texture.destroy(self.context.clone());
                    }
                    slot.fence.fence().reset(vulkan, device).map_err(CoreError::VulkanError)?;
                    slot.in_flight = false;
                    slot.staging_buffers_used = 0;
                }
                Err(VkError::Vulkan(VkResult::VK_TIMEOUT)) => {}
                Err(err) => return Err(CoreError::VulkanError(err)),
            }
        }

        Ok(())
    }

    /// Identifiant du prochain lot d'upload : sert de borne à `has_uploads_pending_before`.
    pub fn batch_cursor(&self) -> u64 {
        self.next_batch_id
    }

    /// Vrai si un lot d'upload antérieur à `cutoff` est encore en cours d'exécution sur le GPU
    /// (il peut alors encore référencer des ressources déchargées depuis).
    pub fn has_uploads_pending_before(&self, cutoff: u64) -> bool {
        self.slots.iter().enumerate().any(|(index, slot)| {
            (slot.in_flight || self.active_slot == Some(index)) && slot.batch_id < cutoff
        })
    }

    pub fn begin(&mut self) -> Result<bool, CoreError> {
        if self.active_slot.is_some() {
            return Err(CoreError::GenericError("An upload batch is already being recorded".to_string()));
        }
        self.collect_completed()?;

        for offset in 0..self.slots.len() {
            let slot_index = (self.next_slot + offset) % self.slots.len();
            let slot = &mut self.slots[slot_index];
            if slot.in_flight {
                continue;
            }
            slot.command_buffer.reset().map_err(CoreError::VulkanError)?;
            slot.command_buffer
                .begin_with_usage(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT)
                .map_err(CoreError::VulkanError)?;
            slot.staging_buffers_used = 0;
            slot.batch_id = self.next_batch_id;
            self.next_batch_id += 1;
            self.active_slot = Some(slot_index);
            self.next_slot = (slot_index + 1) % self.slots.len();
            return Ok(true);
        }

        Ok(false)
    }

    pub fn commit(&mut self) -> Result<(), CoreError> {
        let slot_index = self.active_slot.take().ok_or_else(|| {
            CoreError::GenericError("No upload batch is being recorded".to_string())
        })?;
        let slot = &mut self.slots[slot_index];
        slot.command_buffer.end().map_err(CoreError::VulkanError)?;
        // The following render submission uses this same queue, so it is ordered after the upload.
        slot.command_buffer
            .submit_to_queue(&self.context.device().graphic_queue(), slot.fence.fence().handle())
            .map_err(CoreError::VulkanError)?;
        slot.in_flight = true;
        Ok(())
    }


}

impl UploadContext {

    fn create_staging_buffer(&self, size: u64) -> Result<Buffer, VkError> {
        let vulkan = self.context.vulkan();
        let device = self.context.device();
        let physical_device = self.context.physical_device();
        let mut staging_buffer = Buffer::new(
            vulkan, device,
            &BufferDescription::new(
                size,
                VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT,
                VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
            )
        )?;
        staging_buffer.allocate(vulkan, physical_device, device)?;
        Ok(staging_buffer)
    }

    fn stage_data<T: Copy>(&mut self, data: &[T]) -> Result<StagedBuffer, CoreError> {
        let slot_index = self.active_slot.ok_or_else(|| {
            CoreError::GenericError("No upload batch is being recorded".to_string())
        })?;
        let buffer_index = self.slots[slot_index].staging_buffers_used;
        let size = size_of_val(data) as u64;
        let needs_new_buffer = self.slots[slot_index]
            .staging_buffers
            .get(buffer_index)
            .map_or(true, |buffer| buffer.size() < size);

        if needs_new_buffer {
            let new_buffer = self.create_staging_buffer(size).map_err(CoreError::VulkanError)?;
            let slot = &mut self.slots[slot_index];
            if buffer_index < slot.staging_buffers.len() {
                slot.staging_buffers[buffer_index].destroy(self.context.vulkan(), self.context.device());
                slot.staging_buffers[buffer_index] = new_buffer;
            } else {
                slot.staging_buffers.push(new_buffer);
            }
        }

        let slot = &mut self.slots[slot_index];
        slot.staging_buffers[buffer_index].write(data).map_err(CoreError::VulkanError)?;
        slot.staging_buffers_used += 1;
        Ok(StagedBuffer { slot_index, buffer_index, size })
    }

    fn active_command_buffer(&self) -> Result<&ManagedCommandBuffer, CoreError> {
        let slot_index = self.active_slot.ok_or_else(|| {
            CoreError::GenericError("No upload batch is being recorded".to_string())
        })?;
        Ok(&self.slots[slot_index].command_buffer)
    }

    pub fn copy_buffer(&self, staging_buffer: StagedBuffer, gpu_buffer: &Buffer, usage: VkBufferUsageFlags) {
        let slot = &self.slots[staging_buffer.slot_index];
        let mut destination_access = VkAccessFlags::empty();
        if usage.contains(VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT) {
            destination_access |= VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT;
        }
        if usage.contains(VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT) {
            destination_access |= VkAccessFlags::VK_ACCESS_INDEX_READ_BIT;
        }
        let destination_stage = if destination_access.is_empty() {
            destination_access = VkAccessFlags::VK_ACCESS_MEMORY_READ_BIT;
            VkPipelineStageFlags::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT
        } else {
            VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT
        };

        slot.command_buffer.transfer_buffer_to_buffer(
            &slot.staging_buffers[staging_buffer.buffer_index],
            gpu_buffer,
            staging_buffer.size,
            destination_stage,
            destination_access,
        );
    }

    pub fn create_buffer<T: Copy>(&mut self, data: &[T], usage: VkBufferUsageFlags) -> Result<(Buffer, StagedBuffer), CoreError> {

        let size = (data.len() * size_of::<T>()) as u64;
        let context = self.context.clone();
        let vulkan = context.vulkan();
        let device = context.device();
        let physical_device = context.physical_device();

        let mut gpu_buffer = Buffer::new(
            vulkan, device,
            &BufferDescription::new(size, usage | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)
        ).map_err(|err| CoreError::VulkanError(err))?;

        gpu_buffer.allocate(vulkan, physical_device, device).map_err(|err| CoreError::VulkanError(err))?;

        let staging_buffer = match self.stage_data(data) {
            Ok(buffer) => buffer,
            Err(err) => {
                gpu_buffer.destroy(vulkan, device);
                return Err(err);
            }
        };

        Ok((gpu_buffer, staging_buffer))

    }

    pub fn create_texture(&mut self, texture: &Texture, usage: &TextureUsage) -> Result<GpuTexture, CoreError> {

        //Prevoir ici la transcodification KT2X vers le bon format en fonction de l'usage
        //Modifier le format en fonction de l'usage

        let vulkan = self.context.vulkan();
        let device = self.context.device();
        let physical_device = self.context.physical_device();

        let mut image = Image::new(
            vulkan,
            device,
            &ImageDescription {
                format: match usage {
                    TextureUsage::DataTexture => VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
                    TextureUsage::ColorTexture => VkFormat::VK_FORMAT_R8G8B8A8_SRGB,
                },
                extent: VkExtent3D::new(texture.size.width(), texture.size.height(), 1),
                usage: VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
                memory_properties: VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,
                tiling: VkImageTiling::VK_IMAGE_TILING_OPTIMAL,
                mip_levels: texture.mip_levels,
                ..Default::default()
            }
        ).map_err(|err| CoreError::VulkanError(err))?;
        image.allocate(vulkan, physical_device, device).map_err(|err| CoreError::VulkanError(err))?;

        let image_view = ImageView::new(vulkan, device, &image, &ImageViewDescription {
            view_type: VkImageViewType::VK_IMAGE_VIEW_TYPE_2D,
            image_subresource_range: VkImageSubresourceRange {
                aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                layer_count: image.layers(),
                ..Default::default()
            },
        }).map_err(|err| CoreError::VulkanError(err))?;

        let gpu_texture = GpuTexture {
            image,
            image_view,
            sampler: Sampler::new(&self.context.vulkan(), &self.context.device()).map_err(|err| CoreError::VulkanError(err))?,
            current_layout: Cell::new(VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED),
        };

        self.active_command_buffer()?
            .transition_image_layout(&gpu_texture, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);

        Ok(gpu_texture)

    }

    pub fn copy_texture_chunk(&mut self, data: &[u8], gpu_texture: &GpuTexture, current_mip: u32, start_row: u32, row_count: u32, mip_width: u32) -> Result<(), CoreError> {
        let staged_buffer = self.stage_data(data)?;
        let slot = &self.slots[staged_buffer.slot_index];
        slot.command_buffer.transfer_buffer_to_image_region(
            &slot.staging_buffers[staged_buffer.buffer_index],
            gpu_texture,
            start_row,
            row_count,
            current_mip,
            mip_width,
        );
        Ok(())
    }

    pub fn copy_texture_full(&mut self, data: &[u8], gpu_texture: &GpuTexture) -> Result<(), CoreError> {
        let staged_buffer = self.stage_data(data)?;
        let slot = &self.slots[staged_buffer.slot_index];
        slot.command_buffer.transfer_buffer_to_image(
            &slot.staging_buffers[staged_buffer.buffer_index],
            gpu_texture,
        );
        Ok(())
    }

    pub fn finalize_texture_copy(&self, gpu_texture: &GpuTexture) -> Result<(), CoreError> {
        self.active_command_buffer()?
            .transition_image_layout(gpu_texture, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
        Ok(())
    }

    pub fn retire_texture(&mut self, texture: GpuTexture) -> Result<(), CoreError> {
        let slot_index = self.active_slot.ok_or_else(|| {
            CoreError::GenericError("No upload batch is being recorded".to_string())
        })?;
        self.slots[slot_index].retired_textures.push(texture);
        Ok(())
    }

}