use std::ffi::c_void;
use crate::binding::constants::miscs::VK_QUEUE_FAMILY_IGNORED;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkImageLayout, VkIndexType, VkPipelineBindPoint};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkCommandBufferResetFlags, VkCommandBufferUsageFlags, VkDependencyFlags, VkImageAspectFlags, VkPipelineStageFlags, VkShaderStageFlags};
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBufferCopy, VkBufferImageCopy, VkDeviceSize, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkOffset2D, VkOffset3D, VkRect2D, VkViewport};
use crate::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use crate::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;
use crate::errors::vk_error::VkError;
use crate::toolkit::buffer::Buffer;
use crate::toolkit::image::Image;
use crate::wrappers::{RawCommandBuffer, RawPipeline};

/// Enregistre des commandes pour le GPU, une méthode par commande. Fourni par `CommandPool::allocate_command_buffer`.
///
/// Rien ne s'exécute avant `submit_to_queue`. D'ici là, et jusqu'à ce que le GPU ait fini, c'est à l'appelant de garder en vie
/// les objets cités, de donner des handles du même device et de respecter l'ordre demandé par Vulkan (`begin`, commandes,
/// `end`). Les validation layers signalent les fautes : voir [`wrappers`](crate::wrappers).
///
/// Le command buffer garde en vie son pool et son device : son propre handle est donc toujours valide.
#[derive(Debug)]
pub struct CommandBuffer {
    raw_command_buffer: RawCommandBuffer,
}

impl CommandBuffer {
    pub fn new(raw_command_buffer: RawCommandBuffer) -> Self {
        Self { raw_command_buffer }
    }

    fn vulkan(&self) -> &VkVulkan {
        self.raw_command_buffer.pool().device().vulkan()
    }

    pub fn handle(&self) -> VkHandle {
        self.raw_command_buffer.handle()
    }

    pub fn raw_command_buffer(&self) -> &RawCommandBuffer {
        &self.raw_command_buffer
    }
}

impl CommandBuffer {
    pub fn reset(&self) -> Result<(), VkError> {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_reset_command_buffer(&self.handle(), VkCommandBufferResetFlags::default()) }.into_result()
    }

    pub fn begin(&self) -> Result<(), VkError> {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_begin_command_buffer(&self.handle(), &VkCommandBufferBeginInfo::default()) }.into_result()
    }

    pub fn begin_with_usage(&self, flags: VkCommandBufferUsageFlags) -> Result<(), VkError> {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_begin_command_buffer(&self.handle(), &VkCommandBufferBeginInfo::new(flags)) }.into_result()
    }

    pub fn end(&self) -> Result<(), VkError> {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_end_command_buffer(&self.handle()) }.into_result()
    }

    pub fn begin_rendering(&self, vk_extent: &VkExtent2D, depth_attachment: Option<VkRenderingAttachmentInfo>, color_attachments: &[VkRenderingAttachmentInfo]) {
        let mut rendering_info = VkRenderingInfo::default().render_area(VkRect2D::new(vk_extent)).color_attachments(color_attachments);
        if let Some(depth_attachment) = &depth_attachment {
            rendering_info = rendering_info.depth_attachment(depth_attachment);
        }

        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_3().vk_cmd_begin_rendering(&self.handle(), &rendering_info) };
    }

    pub fn end_rendering(&self) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_3().vk_cmd_end_rendering(&self.handle()) };
    }

    pub fn transition_image_layout(&self, image: &Image, to: VkImageLayout) {
        let from = image.current_layout();
        self.do_transition_image_layout(image, from, to);
        image.set_current_layout(to);
    }

    pub fn bind_graphic_pipeline(&self, pipeline: &RawPipeline) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_bind_pipeline(&self.handle(), VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline.handle()) };
    }

    pub fn bind_graphic_descriptor_sets(&self, vk_pipeline_layout: VkNonDispatchableHandle, first_set: u32, p_descriptor_sets: &[VkNonDispatchableHandle], p_dynamic_offsets: &[u32]) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_bind_descriptor_sets(&self.handle(), VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, vk_pipeline_layout, first_set, p_descriptor_sets, p_dynamic_offsets) };
    }
}

//Viewport and scissor
impl CommandBuffer {
    pub fn set_viewport(&self, vk_extent: &VkExtent2D) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_set_viewport(&self.handle(), 0, &[VkViewport::from(vk_extent)]) };
    }

    pub fn set_scissor(&self, vk_extent: &VkExtent2D) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_set_scissor(&self.handle(), 0, &[VkRect2D::new(vk_extent)]) };
    }

    pub fn set_scissor_rect(&self, offset: VkOffset2D, extent: &VkExtent2D) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_set_scissor(&self.handle(), 0, &[VkRect2D::with_offset(offset, extent)]) };
    }

    pub fn set_viewport_and_scissor(&self, vk_extent: &VkExtent2D) {
        self.set_viewport(vk_extent);
        self.set_scissor(vk_extent);
    }
}

//Draw
impl CommandBuffer {
    pub fn bind_vertex_buffer(&self, first_binding: u32, p_buffers: &[VkNonDispatchableHandle], p_offsets: &[VkDeviceSize]) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_bind_vertex_buffers(&self.handle(), first_binding, p_buffers, p_offsets) };
    }

    pub fn bind_index_buffer(&self, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, index_type: VkIndexType) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_bind_index_buffer(&self.handle(), buffer, offset, index_type) };
    }

    pub fn draw(&self, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_draw(&self.handle(), vertex_count, instance_count, first_vertex, first_instance) };
    }

    pub fn draw_indexed(&self, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_draw_indexed(&self.handle(), index_count, instance_count, first_index, vertex_offset, first_instance) };
    }

    pub fn draw_indexed_indirect(&self, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, draw_count: u32, stride: u32) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_draw_indexed_indirect(&self.handle(), buffer, offset, draw_count, stride) };
    }

    pub fn push_constants<T>(&self, vk_pipeline_layout: VkNonDispatchableHandle, stage_flags: VkShaderStageFlags, offset: u32, p_values: &[T]) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_push_constants(&self.handle(), vk_pipeline_layout, stage_flags, offset, size_of_val(p_values) as _, p_values.as_ptr().cast::<c_void>()) };
    }
}

//Queue
impl CommandBuffer {
    pub fn submit_to_queue(&self, queue: &VkHandle, fence: VkNonDispatchableHandle) -> Result<(), VkError> {
        let command_buffers = [self.handle()];
        let submit_info = VkSubmitInfo::default().command_buffers(&command_buffers);

        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_queue_submit(queue, &[submit_info], fence) }.into_result()
    }
}

//Buffer and image copy
impl CommandBuffer {
    pub fn transfer_buffer_to_buffer(&self, from: &Buffer, to: &Buffer, copy_size: VkDeviceSize, destination_stage: VkPipelineStageFlags, destination_access: VkAccessFlags) {
        let barrier = VkBufferMemoryBarrier::default()
            .src_access_mask(VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT)
            .dst_access_mask(destination_access)
            .src_queue_family_index(VK_QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(VK_QUEUE_FAMILY_IGNORED)
            .buffer(to.handle())
            .size(copy_size);

        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_copy_buffer(&self.handle(), from.handle(), to.handle(), &[VkBufferCopy::full(copy_size)]) };
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_pipeline_barrier(&self.handle(), VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, destination_stage, VkDependencyFlags::empty(), &[], &[barrier], &[]) };
    }

    pub fn transfer_buffer_to_image(&self, from: &Buffer, to: &Image) {
        // SAFETY: voir `CommandBuffer`.
        unsafe {
            self.vulkan().v1_0().vk_cmd_copy_buffer_to_image(
                &self.handle(),
                from.handle(),
                to.raw_image().handle(),
                VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                &[VkBufferImageCopy {
                    image_subresource: VkImageSubresourceLayers {
                        aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                        layer_count: to.raw_image().layers(),
                        ..Default::default()
                    },
                    image_extent: to.raw_image().extent(),
                    ..Default::default()
                }],
            )
        };
    }

    pub fn transfer_buffer_to_image_region(&self, from: &Buffer, to: &Image, start_row: u32, row_count: u32, mip_level: u32, mip_width: u32) {
        // SAFETY: voir `CommandBuffer`.
        unsafe {
            self.vulkan().v1_0().vk_cmd_copy_buffer_to_image(
                &self.handle(),
                from.handle(),
                to.raw_image().handle(),
                VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                &[VkBufferImageCopy {
                    buffer_offset: 0,
                    buffer_row_length: 0,
                    buffer_image_height: 0,
                    image_offset: VkOffset3D::new(0, start_row as i32, 0),
                    image_extent: VkExtent3D::new(mip_width, row_count, 1),
                    image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, mip_level, ..Default::default() },
                }],
            )
        };
    }
}

//Image transition
impl CommandBuffer {
    fn do_transition_image_layout(&self, image: &Image, from: VkImageLayout, to: VkImageLayout) {
        if from == to {
            return;
        }

        let raw_image = image.raw_image();
        let mut barrier = VkImageMemoryBarrier::transition_layout(raw_image.handle(), raw_image.format(), raw_image.layers(), raw_image.mip_levels(), from, to);

        let (src_stage, dst_stage) = match (from, to) {
            (VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::empty();
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT)
            }
            (VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_SHADER_READ_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT)
            }
            (VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::empty();
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT)
            }
            // Frame 2+: depth attachment reused from a previous frame-in-flight slot.
            // LOAD_OP_CLEAR will overwrite the content; barrier ensures pipeline ordering.
            (VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT)
            }
            (VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL) => {
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)
            }
            (VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_SHADER_READ_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT)
            }
            // Frame 2+: geometry color was left in SHADER_READ_ONLY after the UI pass sampled it.
            (VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_SHADER_READ_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)
            }
            // Swapchain image: returned by WSI in PRESENT_SRC after the first presentation.
            (VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::empty();
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)
            }
            (VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT)
            }
            // Geometry a écrit la depth (ATTACHMENT_OPTIMAL) → skybox va la lire (READ_ONLY_OPTIMAL)
            (VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT)
            }
            // Frame 2+ : depth était en READ_ONLY (fin de frame précédente) → geometry va l'écrire
            (VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT)
            }
            _ => {
                // Conservative full-barrier fallback for any unhandled transition.
                // ALL_COMMANDS + MEMORY_READ|WRITE is always correct, though not optimal.
                tracing::warn!("layout_transition: unhandled transition {:?} → {:?}, using full barrier fallback", from, to);
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_MEMORY_READ_BIT | VkAccessFlags::VK_ACCESS_MEMORY_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_MEMORY_READ_BIT | VkAccessFlags::VK_ACCESS_MEMORY_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT)
            }
        };

        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_pipeline_barrier(&self.handle(), src_stage, dst_stage, VkDependencyFlags::empty(), &[], &[], &[barrier]) };
    }
}
