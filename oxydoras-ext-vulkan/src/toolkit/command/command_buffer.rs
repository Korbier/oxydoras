use std::ffi::c_void;
use crate::binding::constants::miscs::VK_QUEUE_FAMILY_IGNORED;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFrontFace, VkImageLayout, VkIndexType, VkPipelineBindPoint};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkCommandBufferResetFlags, VkCommandBufferUsageFlags, VkCullModeFlags, VkDependencyFlags, VkPipelineStageFlags, VkShaderStageFlags};
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBufferCopy, VkBufferImageCopy, VkDeviceSize, VkExtent2D, VkOffset2D, VkRect2D, VkViewport};
use crate::binding::vk_vulkan_1_3::vk_flags::VkPipelineStageFlags2;
use crate::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use crate::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;
use crate::errors::vk_error::VkError;
use crate::toolkit::buffer::Buffer;
use crate::toolkit::command::image_copy::{self, BufferImageRegion};
use crate::toolkit::command::layout_usage::barrier_usages;
use crate::toolkit::descriptor_set::DescriptorSet;
use crate::toolkit::image::Image;
use crate::toolkit::image::image_resource::ImageResource;
use crate::toolkit::pipeline::Pipeline;
use crate::toolkit::pipeline::pipeline_layout::PipelineLayout;
use crate::toolkit::timestamp_pool::TimestampPool;
use crate::wrappers::RawCommandBuffer;

/// Enregistre des commandes pour le GPU, une méthode par commande. Fourni par `CommandPool::allocate_command_buffer`.
///
/// Rien ne s'exécute avant [`Queue::submit`](crate::toolkit::context::queue::Queue::submit). D'ici là, et jusqu'à ce que le GPU
/// ait fini, c'est à l'appelant de garder en vie les objets cités, de donner des objets du même device et de respecter l'ordre
/// demandé par Vulkan (`begin`, commandes, `end`). Les validation layers signalent les fautes : voir [`toolkit`](crate::toolkit#ce-qui-reste-à-lappelant).
///
/// Le command buffer garde en vie son pool et son device : son propre handle est donc toujours valide. Il rend sa place au pool
/// quand il est détruit : le garder lui aussi jusqu'à ce que le GPU ait fini.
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

    pub fn raw(&self) -> &RawCommandBuffer {
        &self.raw_command_buffer
    }
}

impl CommandBuffer {
    pub fn reset(&self) -> Result<(), VkError> {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_reset_command_buffer(&self.handle(), VkCommandBufferResetFlags::default()) }.into_result()
    }

    /// Commence un enregistrement qui sera envoyé une seule fois, et efface le précédent. Le cas d'une frame.
    pub fn begin(&self) -> Result<(), VkError> {
        self.begin_with_usage(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT)
    }

    /// Pour envoyer plusieurs fois le même enregistrement : `VkCommandBufferUsageFlags::empty()`. Il ne doit alors pas changer la
    /// disposition d'une image, voir [`ImageResource`].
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

    pub fn bind_graphic_pipeline(&self, pipeline: &Pipeline) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_bind_pipeline(&self.handle(), VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline.handle()) };
    }

    /// Donne ses ressources au shader : `descriptor_sets[0]` devient le set numéro `first_set`, et ainsi de suite.
    ///
    /// `dynamic_offsets` : un décalage en octets par binding de type `..._DYNAMIC`, dans l'ordre des sets puis des bindings.
    pub fn bind_graphic_descriptor_sets(&self, pipeline_layout: &PipelineLayout, first_set: u32, descriptor_sets: &[&DescriptorSet], dynamic_offsets: &[u32]) {
        // Vulkan interdit une liste vide.
        if descriptor_sets.is_empty() {
            return;
        }

        with_list(descriptor_sets.iter().map(|descriptor_set| descriptor_set.handle()), |descriptor_sets| {
            // SAFETY: voir `CommandBuffer`.
            unsafe { self.vulkan().v1_0().vk_cmd_bind_descriptor_sets(&self.handle(), VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline_layout.handle(), first_set, descriptor_sets, dynamic_offsets) };
        });
    }
}

//Viewport et scissor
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

//Faces
impl CommandBuffer {
    /// Les faces à ne pas dessiner, pour les dessins suivants. Le pipeline doit avoir `VK_DYNAMIC_STATE_CULL_MODE` dans ses `dynamic_states` : son
    /// `cull_mode` ne sert alors plus.
    pub fn set_cull_mode(&self, cull_mode: VkCullModeFlags) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_3().vk_cmd_set_cull_mode(&self.handle(), cull_mode) };
    }

    /// Le sens dans lequel tournent, à l'écran, les sommets d'une face avant. Le pipeline doit avoir `VK_DYNAMIC_STATE_FRONT_FACE` dans ses
    /// `dynamic_states`. Un objet en miroir a besoin de `VK_FRONT_FACE_CLOCKWISE`, les autres de `VK_FRONT_FACE_COUNTER_CLOCKWISE`.
    pub fn set_front_face(&self, front_face: VkFrontFace) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_3().vk_cmd_set_front_face(&self.handle(), front_face) };
    }
}

//Dessin
impl CommandBuffer {
    /// Chaque buffer va avec l'offset de son premier sommet, en octets. `vertex_buffers[0]` devient le binding numéro `first_binding`.
    pub fn bind_vertex_buffers(&self, first_binding: u32, vertex_buffers: &[(&Buffer, VkDeviceSize)]) {
        // Vulkan interdit une liste vide.
        if vertex_buffers.is_empty() {
            return;
        }

        with_list(vertex_buffers.iter().map(|(buffer, _)| buffer.handle()), |buffers| {
            with_list(vertex_buffers.iter().map(|(_, offset)| *offset), |offsets| {
                // SAFETY: voir `CommandBuffer`.
                unsafe { self.vulkan().v1_0().vk_cmd_bind_vertex_buffers(&self.handle(), first_binding, buffers, offsets) };
            });
        });
    }

    pub fn bind_index_buffer(&self, buffer: &Buffer, offset: VkDeviceSize, index_type: VkIndexType) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_bind_index_buffer(&self.handle(), buffer.handle(), offset, index_type) };
    }

    pub fn draw(&self, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_draw(&self.handle(), vertex_count, instance_count, first_vertex, first_instance) };
    }

    pub fn draw_indexed(&self, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_draw_indexed(&self.handle(), index_count, instance_count, first_index, vertex_offset, first_instance) };
    }

    /// Dessine selon des `VkDrawIndexedIndirectCommand` lues par le GPU dans `buffer`, à partir de `offset`. `stride` sépare le
    /// début de deux commandes, en octets : `size_of::<VkDrawIndexedIndirectCommand>()` si elles se suivent.
    ///
    /// `draw_count` supérieur à 1 demande `DeviceDescription::use_multi_draw_indirect`. Un `first_instance` non nul dans une
    /// commande demande `DeviceDescription::use_draw_indirect_first_instance`.
    pub fn draw_indexed_indirect(&self, buffer: &Buffer, offset: VkDeviceSize, draw_count: u32, stride: u32) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_draw_indexed_indirect(&self.handle(), buffer.handle(), offset, draw_count, stride) };
    }

    /// Donne quelques valeurs au shader sans passer par un buffer. `offset` et la taille de `values`, en octets, sont des
    /// multiples de 4, dans une plage déclarée par `pipeline_layout`. 128 octets sont garantis partout.
    pub fn push_constants<T: Copy>(&self, pipeline_layout: &PipelineLayout, stage_flags: VkShaderStageFlags, offset: u32, values: &[T]) {
        // Vulkan interdit une taille nulle.
        if size_of_val(values) == 0 {
            return;
        }

        // SAFETY: voir `CommandBuffer`. `values` contient bien `size_of_val(values)` octets, que Vulkan copie pendant l'appel.
        unsafe { self.vulkan().v1_0().vk_cmd_push_constants(&self.handle(), pipeline_layout.handle(), stage_flags, offset, size_of_val(values) as _, values.as_ptr().cast::<c_void>()) };
    }
}

//Copies
impl CommandBuffer {
    /// Attend que `from` ait fini avec ce buffer, avant de laisser `to` s'en servir. Chacun est une étape du GPU et l'accès
    /// qu'elle fait.
    ///
    /// Sans barrière, le GPU mélange librement deux usages d'un même buffer, y compris entre deux envois. Il en faut donc une dès
    /// que l'un des deux écrit. Par exemple, pour changer un vertex buffer déjà utilisé par une frame :
    ///
    /// 1. `buffer_barrier(&buffer, SOMMETS, COPIE)` : les dessins précédents ont fini de lire ;
    /// 2. `transfer_buffer_to_buffer`, autant de fois que nécessaire, à des endroits différents ;
    /// 3. `buffer_barrier(&buffer, COPIE, SOMMETS)` : les dessins suivants voient les nouvelles valeurs.
    ///
    /// Avec `SOMMETS = (VERTEX_INPUT, VERTEX_ATTRIBUTE_READ)` et `COPIE = (TRANSFER, TRANSFER_WRITE)`. Interdit entre
    /// `begin_rendering` et `end_rendering`.
    pub fn buffer_barrier(&self, buffer: &Buffer, from: (VkPipelineStageFlags, VkAccessFlags), to: (VkPipelineStageFlags, VkAccessFlags)) {
        let barrier =
            VkBufferMemoryBarrier::default().src_access_mask(from.1).dst_access_mask(to.1).src_queue_family_index(VK_QUEUE_FAMILY_IGNORED).dst_queue_family_index(VK_QUEUE_FAMILY_IGNORED).buffer(buffer.handle()).size(buffer.size());

        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_pipeline_barrier(&self.handle(), from.0, to.0, VkDependencyFlags::empty(), &[], &[barrier], &[]) };
    }

    /// Copie `region`. Ne fait rien si sa taille est nulle.
    ///
    /// N'attend rien et ne rend rien visible : entourer les copies de deux [`buffer_barrier`](Self::buffer_barrier).
    ///
    /// Renvoie `VkError::BufferCopyOutOfBounds` si la région sort d'un des deux buffers. Entre un buffer et lui-même, les deux
    /// parties ne doivent pas se chevaucher.
    pub fn transfer_buffer_to_buffer(&self, from: &Buffer, to: &Buffer, region: &VkBufferCopy) -> Result<(), VkError> {
        from.check_copy(region.src_offset, region.size)?;
        to.check_copy(region.dst_offset, region.size)?;
        if region.size == 0 {
            return Ok(());
        }

        // SAFETY: voir `CommandBuffer`. La région est dans les deux buffers, vérifié au-dessus.
        unsafe { self.vulkan().v1_0().vk_cmd_copy_buffer(&self.handle(), from.handle(), to.handle(), &[*region]) };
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

//Disposition des images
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

//Mesures de temps
impl CommandBuffer {
    /// Vide le pool, avant d'y écrire à nouveau. Le GPU a fini de s'en servir, et `TimestampPool::read` a donné les mesures à garder.
    ///
    /// Interdit entre `begin_rendering` et `end_rendering`.
    pub fn reset_timestamps(&self, pool: &TimestampPool) {
        // SAFETY: voir `CommandBuffer`.
        unsafe { self.vulkan().v1_0().vk_cmd_reset_query_pool(&self.handle(), pool.handle(), 0, pool.capacity()) };
        pool.start_again();
    }

    /// Note l'heure quand toutes les commandes précédentes sont terminées, à la place suivante du pool.
    ///
    /// Renvoie `VkError::TimestampPoolFull` s'il n'y a plus de place.
    pub fn write_timestamp(&self, pool: &TimestampPool) -> Result<(), VkError> {
        let query = pool.next_query()?;
        // SAFETY: voir `CommandBuffer`. `query` est dans le pool, et `Device` active toujours `synchronization2`.
        unsafe { self.vulkan().v1_3().vk_cmd_write_timestamp_2(&self.handle(), VkPipelineStageFlags2::VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, pool.handle(), query) };
        Ok(())
    }
}

/// Passe à `action` la liste des `items`, sans allocation jusqu'à 8 éléments : ces commandes reviennent à chaque objet dessiné.
fn with_list<T: Copy + Default>(items: impl ExactSizeIterator<Item = T>, action: impl FnOnce(&[T])) {
    let count = items.len();
    let mut small = [T::default(); 8];
    if count > small.len() {
        return action(&items.collect::<Vec<_>>());
    }

    for (place, item) in small.iter_mut().zip(items) {
        *place = item;
    }
    action(&small[..count])
}
