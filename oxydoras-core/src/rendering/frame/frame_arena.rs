use bytemuck::NoUninit;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::vk::VkBufferUsageFlags;
use crate::rendering::frame::frame_storage::{FrameSlice, FrameStorage};

/// Ce que le CPU envoie au GPU pour une seule frame : caméra, position des objets, sommets d'une interface...
///
/// Tout s'écrit à la suite, dans un seul buffer. Chaque frame en vol a le sien, et le moteur le vide quand le GPU a fini de le lire :
/// il n'y a ni buffer à créer à chaque frame, ni risque de modifier ce que le GPU est en train de lire.
///
/// Le [`Renderer`](crate::rendering::Renderer) la reçoit dans [`RenderFrame::arena`](crate::rendering::RenderFrame::arena) :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::RenderFrame;
/// use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
///
/// /// `sets` contient un descriptor set par frame en vol.
/// fn link_camera(frame: &RenderFrame, sets: &[DescriptorSet]) -> Result<(), GameError> {
///     let matrix = frame.view.cameras.main().clip_from_world(frame.aspect_ratio());
///     let camera = frame.arena.push(&[matrix])?;
///     sets[frame.index].link(0, &camera)?;
///     Ok(())
/// }
/// ```
///
/// Ce qui ne change pas, comme un mesh ou une texture, n'a rien à faire ici : il serait recopié à chaque frame. Il passe une seule fois, par
/// [`Staging`](crate::rendering::Staging).
#[derive(Debug, Clone, Copy)]
pub struct FrameArena<'a> {
    pub(in crate::rendering) device: &'a Device,
    pub(in crate::rendering) storage: &'a FrameStorage,
}

impl<'a> FrameArena<'a> {
    /// Le plus grand écart que Vulkan laisse un GPU exiger entre deux uniform buffers, ou entre deux storage buffers.
    pub const ALIGNMENT: u64 = FrameStorage::ALIGNMENT;

    /// La taille de départ du buffer, en octets. Assez pour un millier de matrices.
    pub const INITIAL_SIZE: u64 = FrameStorage::INITIAL_SIZE;

    /// Tout ce qu'un shader ou un dessin peut lire. Les copies aussi, pour de petites données qui changent à chaque frame.
    pub(in crate::rendering) const USAGE: VkBufferUsageFlags = VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT
        .union(VkBufferUsageFlags::VK_BUFFER_USAGE_STORAGE_BUFFER_BIT)
        .union(VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT)
        .union(VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT)
        .union(VkBufferUsageFlags::VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT)
        .union(VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);

    /// Copie `values` et dit où elles sont. Le buffer grandit s'il le faut.
    ///
    /// Regrouper ce qui va ensemble : mille matrices en un seul appel se suivent, alors que mille appels les espacent de
    /// [`ALIGNMENT`](Self::ALIGNMENT) octets.
    ///
    /// `NoUninit` refuse à la compilation un type avec des octets de remplissage, dont les champs seraient décalés dans le shader. Pour
    /// un type du jeu : `#[repr(C)]` et `#[derive(Clone, Copy, bytemuck::NoUninit)]`. Les vecteurs et les matrices de glam conviennent.
    pub fn push<T: NoUninit>(&self, values: &[T]) -> Result<FrameSlice<'a>, VkError> {
        self.storage.push(self.device, values)
    }
}
