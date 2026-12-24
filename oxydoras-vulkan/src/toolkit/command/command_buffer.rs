use std::ffi::c_void;
use crate::binding::constants::miscs::VK_QUEUE_FAMILY_IGNORED;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkImageLayout, VkIndexType, VkPipelineBindPoint};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkCommandBufferResetFlags, VkCommandBufferUsageFlags, VkDependencyFlags, VkPipelineStageFlags, VkShaderStageFlags};
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBufferCopy, VkBufferImageCopy, VkDeviceSize, VkExtent2D, VkOffset2D, VkRect2D, VkViewport};
use crate::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use crate::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;
use crate::errors::vk_error::VkError;
use crate::toolkit::buffer::Buffer;
use crate::toolkit::command::image_copy::{self, BufferImageRegion};
use crate::toolkit::command::layout_usage::barrier_usages;
use crate::toolkit::image::Image;
use crate::toolkit::image_resource::ImageResource;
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
    /// Copie `region`, puis rend le résultat visible à `destination_stage` et `destination_access`. Ne fait rien si sa taille est nulle.
    ///
    /// Renvoie `VkError::BufferCopyOutOfBounds` si la région sort d'un des deux buffers. Entre un buffer et lui-même, les deux
    /// parties ne doivent pas se chevaucher.
    pub fn transfer_buffer_to_buffer(&self, from: &Buffer, to: &Buffer, region: &VkBufferCopy, destination_stage: VkPipelineStageFlags, destination_access: VkAccessFlags) -> Result<(), VkError> {
        from.check_copy(region.src_offset, region.size)?;
        to.check_copy(region.dst_offset, region.size)?;
        if region.size == 0 {
            return Ok(());
        }

        let barrier = VkBufferMemoryBarrier::default()
            .src_access_mask(VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT)
            .dst_access_mask(destination_access)
            .src_queue_family_index(VK_QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(VK_QUEUE_FAMILY_IGNORED)
            .buffer(to.handle())
            .offset(region.dst_offset)
            .size(region.size);

        // SAFETY: voir `CommandBuffer`. La région est dans les deux buffers, vérifié au-dessus.
        unsafe { self.vulkan().v1_0().vk_cmd_copy_buffer(&self.handle(), from.handle(), to.handle(), &[*region]) };
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_pipeline_barrier(&self.handle(), VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, destination_stage, VkDependencyFlags::empty(), &[], &[barrier], &[]) };
        Ok(())
    }

    /// Remplit le premier niveau de mipmap, toutes couches comprises, avec le début du buffer.
    ///
    /// L'image doit être en `TRANSFER_DST_OPTIMAL`. Pour un format qui a une profondeur et un stencil, seule la profondeur est copiée.
    pub fn transfer_buffer_to_image(&self, from: &Buffer, to: &Image) -> Result<(), VkError> {
        self.copy_buffer_to_image(from, to, image_copy::full_copy(from, to)?);
        Ok(())
    }

    /// Remplit une partie de l'image, pour l'envoyer en plusieurs fois. Mêmes conditions que `transfer_buffer_to_image`.
    ///
    /// Un seul buffer peut contenir plusieurs morceaux, chacun à son `buffer_offset`.
    pub fn transfer_buffer_to_image_region(&self, from: &Buffer, to: &Image, region: &BufferImageRegion) -> Result<(), VkError> {
        self.copy_buffer_to_image(from, to, image_copy::region_copy(from, to, region)?);
        Ok(())
    }

    /// `region` vient d'`image_copy`, qui l'a vérifiée.
    fn copy_buffer_to_image(&self, from: &Buffer, to: &Image, region: VkBufferImageCopy) {
        // SAFETY: voir `CommandBuffer`. La région est dans le buffer et dans l'image, qui est dans la bonne disposition.
        unsafe { self.vulkan().v1_0().vk_cmd_copy_buffer_to_image(&self.handle(), from.handle(), to.handle(), VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, &[region]) };
    }
}

//Image transition
impl CommandBuffer {
    /// Prépare l'image pour son prochain usage : attend ceux d'avant, et change sa disposition si besoin.
    ///
    /// À appeler aussi quand la disposition ne change pas, par exemple avant de dessiner à nouveau dans la même image : sans
    /// barrière, les deux écritures pourraient se mélanger.
    ///
    /// Pour une image du swapchain, l'envoi doit attendre le sémaphore de l'acquisition à l'étape où elle sert, en général
    /// `COLOR_ATTACHMENT_OUTPUT`.
    pub fn transition_image_layout(&self, image: &dyn ImageResource, to: VkImageLayout) {
        let from = image.current_layout();
        let Some(((src_stage, src_access), (dst_stage, dst_access))) = barrier_usages(from, to) else {
            return;
        };

        let barrier = VkImageMemoryBarrier::transition_layout(image.handle(), image.format(), image.layers(), image.mip_levels(), from, to).src_access_mask(src_access).dst_access_mask(dst_access);
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_pipeline_barrier(&self.handle(), src_stage, dst_stage, VkDependencyFlags::empty(), &[], &[], &[barrier]) };
        image.tracked_layout().set(to);
    }
}
