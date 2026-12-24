use std::ffi::c_void;
use std::sync::Arc;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkImageLayout, VkIndexType, VkPipelineBindPoint};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkCommandBufferResetFlags, VkCommandBufferUsageFlags, VkDependencyFlags, VkImageAspectFlags, VkPipelineStageFlags, VkShaderStageFlags};
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBufferCopy, VkBufferImageCopy, VkDeviceSize, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkOffset2D, VkOffset3D, VkRect2D, VkViewport};
use crate::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use crate::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;
use crate::engine::pipeline::managed_pipeline::ManagedPipeline;
use crate::engine::vulkan_context::VulkanContext;
use crate::errors::vk_error::VkError;
use crate::engine::image::image_resource_trait::ImageResourceTrait;
use crate::wrappers::buffer::Buffer;
use crate::wrappers::command_buffer::CommandBuffer;

#[derive(Debug)]
pub struct CommandBuffer {
    context: Arc<VulkanContext>,
    command_buffer: CommandBuffer,
}

impl CommandBuffer {

    pub fn new(context: Arc<VulkanContext>, command_buffer: RawCommandBuffer) -> Result<Self, VkError> {
        Ok(Self {
            context: context.clone(),
            command_buffer,
        })
    }

    fn vulkan(&self) -> &VkVulkan {
        self.context.vulkan()
    }

    pub fn command_buffer(&self) -> &CommandBuffer {
        &self.command_buffer
    }

}


impl ManagedCommandBuffer {

    pub fn reset(&self) -> Result<(), VkError> {
        self.vulkan().vk_vulkan_1_0.vk_reset_command_buffer(&self.command_buffer.handle(), VkCommandBufferResetFlags::default()).into_result()
    }

    pub fn begin(&self) -> Result<(), VkError> {
        self.vulkan().vk_vulkan_1_0.vk_begin_command_buffer(&self.command_buffer.handle(), &VkCommandBufferBeginInfo::default()).into_result()
    }

    pub fn begin_with_usage(&self, flags: VkCommandBufferUsageFlags) -> Result<(), VkError> {
        self.vulkan().vk_vulkan_1_0.vk_begin_command_buffer(&self.command_buffer.handle(), &VkCommandBufferBeginInfo::new(flags)).into_result()
    }

    pub fn end(&self) -> Result<(), VkError> {
        self.vulkan().vk_vulkan_1_0.vk_end_command_buffer(&self.command_buffer.handle()).into_result()
    }

    pub fn begin_rendering(&self, vk_extent: &VkExtent2D, depth_attachment: Option<VkRenderingAttachmentInfo>, color_attachments: &[VkRenderingAttachmentInfo]) {

        let mut rendering_info = VkRenderingInfo {
            render_area: VkRect2D::new(vk_extent),
            color_attachment_count: color_attachments.len() as _,
            p_color_attachments: color_attachments.as_ptr(),
            ..Default::default()
        };

        if let Some(ref depth_attachment) = depth_attachment {
            rendering_info.p_depth_attachment = depth_attachment as *const _;
        }

        self.vulkan().vk_vulkan_1_3.vk_cmd_begin_rendering(&self.command_buffer.handle(), &rendering_info);

    }

    pub fn end_rendering(&self) {
        self.vulkan().vk_vulkan_1_3.vk_cmd_end_rendering(&self.command_buffer.handle());
    }

    pub fn transition_image_layout(&self, image: &dyn ImageResourceTrait, to: VkImageLayout) {
        let from = image.layout();
        self.do_transition_image_layout(image, from, to);
        image.set_layout(to);
    }

    pub fn bind_graphic_pipeline(&self, pipeline: &ManagedPipeline) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_bind_pipeline(
            &self.command_buffer.handle(),
            VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS,
            pipeline.pipeline().handle()
        );
    }

    pub fn bind_graphic_descriptor_sets(&self, vk_pipeline_layout: VkNonDispatchableHandle, first_set: u32, p_descriptor_sets: &[VkNonDispatchableHandle], p_dynamic_offsets: &[u32]) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_bind_descriptor_sets(
            &self.command_buffer.handle(),
            VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS,
            vk_pipeline_layout, first_set, p_descriptor_sets, p_dynamic_offsets
        );
    }

}

//Viewport and scissor
impl ManagedCommandBuffer {

    pub fn set_viewport(&self, vk_extent: &VkExtent2D) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_set_viewport(&self.command_buffer.handle(),0, 1,&[VkViewport::from(vk_extent)]);
    }

    pub fn set_scissor(&self, vk_extent: &VkExtent2D) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_set_scissor(&self.command_buffer.handle(),0, 1,&[VkRect2D::new(vk_extent)]);
    }

    pub fn set_scissor_rect(&self, offset: VkOffset2D, extent: &VkExtent2D) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_set_scissor(&self.command_buffer.handle(),0, 1,&[VkRect2D::with_offset(offset, extent)]);
    }

    pub fn set_viewport_and_scissor(&self, vk_extent: &VkExtent2D) {
        self.set_viewport(vk_extent);
        self.set_scissor(vk_extent);
    }

}

//Draw
impl ManagedCommandBuffer {

    pub fn bind_vertex_buffer(&self, first_binding: u32, binding_count: u32, p_buffers: &[VkNonDispatchableHandle], p_offsets: &[VkDeviceSize])  {
        self.vulkan().vk_vulkan_1_0.vk_cmd_bind_vertex_buffer(&self.command_buffer.handle(), first_binding, binding_count, p_buffers, p_offsets);
    }

    pub fn bind_index_buffer(&self, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, index_type: VkIndexType) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_bind_index_buffer(&self.command_buffer.handle(), buffer, offset, index_type);
    }

    pub fn draw(&self, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_draw(&self.command_buffer.handle(),vertex_count, instance_count,first_vertex, first_instance);
    }

    pub fn draw_indexed(&self, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32)  {
        self.vulkan().vk_vulkan_1_0.vk_cmd_draw_indexed(&self.command_buffer.handle(), index_count, instance_count, first_index, vertex_offset, first_instance);
    }

    pub fn draw_indexed_indirect(&self, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, draw_count: u32, stride: u32) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_draw_indexed_indirect(&self.command_buffer.handle(), buffer, offset, draw_count, stride);
    }

    pub fn push_constants<T>(&self, vk_pipeline_layout: VkNonDispatchableHandle, stage_flags: VkShaderStageFlags, offset: u32, p_values: &[T]) {
        unsafe { self.vulkan().vk_vulkan_1_0.vk_cmd_push_constants(&self.command_buffer.handle(), vk_pipeline_layout, stage_flags, offset, size_of_val(p_values) as _, p_values.as_ptr().cast::<c_void>()); }
    }

}

//Queue
impl ManagedCommandBuffer {

    pub fn submit_to_queue(&self, queue: &VkHandle, fence: VkNonDispatchableHandle) -> Result<(), VkError> {

        let command_buffers = &[self.command_buffer.handle()];

        let submit_info = VkSubmitInfo {
            command_buffer_count: command_buffers.len() as _,
            p_command_buffers: command_buffers.as_ptr(),
            ..Default::default()
        };

        self.vulkan().vk_vulkan_1_0.vk_queue_submit(queue, &[submit_info], fence).into_result()

    }

}

//Buffer and image copy {
impl ManagedCommandBuffer {

    pub fn transfer_buffer_to_buffer(
        &self,
        from: &Buffer,
        to: &Buffer,
        copy_size: VkDeviceSize,
        destination_stage: VkPipelineStageFlags,
        destination_access: VkAccessFlags,
    ) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_copy_buffer(&self.command_buffer.handle(), from.handle(), to.handle(), &[VkBufferCopy::full(copy_size)]);
        self.vulkan().vk_vulkan_1_0.vk_cmd_pipeline_barrier(
            &self.command_buffer.handle(),
            VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT,
            destination_stage,
            VkDependencyFlags::empty(),
            &[],
            &[VkBufferMemoryBarrier {
                src_access_mask: VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT,
                dst_access_mask: destination_access,
                src_queue_family_index: u32::MAX,
                dst_queue_family_index: u32::MAX,
                buffer: to.handle(),
                offset: 0,
                size: copy_size,
                ..Default::default()
            }],
            &[],
        );
    }

    pub fn transfer_buffer_to_image(&self, from: &Buffer, to: &dyn ImageResourceTrait) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_copy_buffer_to_image(
            &self.command_buffer.handle(),
            from.handle(),
            to.image().handle(),
            VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
            &[VkBufferImageCopy {
                image_subresource: VkImageSubresourceLayers {
                    aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                    layer_count: to.image().layers,
                    ..Default::default()
                },
                image_extent: to.image().extent,
                ..Default::default()
            }]
        );
    }

    pub fn transfer_buffer_to_image_region(&self, from: &Buffer, to: &dyn ImageResourceTrait, start_row: u32, row_count: u32, mip_level: u32, mip_width: u32) {
        self.vulkan().vk_vulkan_1_0.vk_cmd_copy_buffer_to_image(
            &self.command_buffer.handle(),
            from.handle(),
            to.image().handle(),
            VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
            &[VkBufferImageCopy {
                buffer_offset: 0,
                buffer_row_length: 0,
                buffer_image_height: 0,
                image_offset: VkOffset3D::new(0, start_row, 0),
                image_extent: VkExtent3D::new(mip_width, row_count, 1),
                image_subresource: VkImageSubresourceLayers {
                    aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                    layer_count: 1,
                    mip_level,
                    ..Default::default()
                },
                ..Default::default()
            }]
        );
    }

}

//Image transition
impl ManagedCommandBuffer {

    fn do_transition_image_layout(&self, image: &dyn ImageResourceTrait, from: VkImageLayout, to: VkImageLayout) {

        if from == to {
            return;
        }

        let vk_image = &image.image();
        let mut barrier = VkImageMemoryBarrier::transition_layout(vk_image.handle(), vk_image.format, vk_image.layers, vk_image.mip_levels, from, to);

        let (src_stage, dst_stage) = match (from, to) {
            (VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::empty();
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT)
            },
            (VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_SHADER_READ_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT)
            },
            (VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::empty();
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT)
            },
            // Frame 2+: depth attachment reused from a previous frame-in-flight slot.
            // LOAD_OP_CLEAR will overwrite the content; barrier ensures pipeline ordering.
            (VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT)
            },
            (VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL) => {
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)
            }
            (VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_SHADER_READ_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT)
            },
            // Frame 2+: geometry color was left in SHADER_READ_ONLY after the UI pass sampled it.
            (VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_SHADER_READ_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)
            },
            // Swapchain image: returned by WSI in PRESENT_SRC after the first presentation.
            (VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::empty();
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)
            },
            (VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT)
            },
            // Geometry a écrit la depth (ATTACHMENT_OPTIMAL) → skybox va la lire (READ_ONLY_OPTIMAL)
            (VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT)
            },
            // Frame 2+ : depth était en READ_ONLY (fin de frame précédente) → geometry va l'écrire
            (VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL) => {
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VkAccessFlags::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT)
            },
            _ => {
                // Conservative full-barrier fallback for any unhandled transition.
                // ALL_COMMANDS + MEMORY_READ|WRITE is always correct, though not optimal.
                tracing::warn!("layout_transition: unhandled transition {:?} → {:?}, using full barrier fallback", from, to);
                barrier.src_access_mask = VkAccessFlags::VK_ACCESS_MEMORY_READ_BIT | VkAccessFlags::VK_ACCESS_MEMORY_WRITE_BIT;
                barrier.dst_access_mask = VkAccessFlags::VK_ACCESS_MEMORY_READ_BIT | VkAccessFlags::VK_ACCESS_MEMORY_WRITE_BIT;
                (VkPipelineStageFlags::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT)
            }
        };

        self.vulkan().vk_vulkan_1_0.vk_cmd_pipeline_barrier(&self.command_buffer.vk_handle, src_stage, dst_stage, VkDependencyFlags::empty(), &[], &[], &[barrier]);

    }

}