use bytemuck::NoUninit;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::vk::VkBufferUsageFlags;
use crate::rendering::frame::frame_storage::{FrameSlice, FrameStorage};

/// Le passage vers la mémoire du GPU, pour ce qui y reste : meshes, textures et matériaux. Le CPU ne peut pas toujours écrire directement
/// dans cette mémoire : il écrit ici, et une commande copie.
///
/// À part de [`FrameArena`](crate::rendering::FrameArena), qui ne porte que les données d'une seule frame. Un chargement peut peser mille fois
/// plus lourd qu'une frame ordinaire, et n'a pas à la faire grossir.
///
/// Comme pour l'arène, chaque frame en vol a le sien, le moteur le vide quand le GPU a fini, il grandit s'il le faut et rend sa mémoire après
/// quelques secondes de calme.
///
/// Il a aussi un budget : `renderer.upload_budget`, dans la configuration. [`GpuMeshes`](crate::rendering::GpuMeshes) et
/// [`GpuTextures`](crate::rendering::GpuTextures) s'arrêtent quand il est épuisé, et reprennent à la frame suivante, là où ils en étaient. Une grosse
/// ressource arrive ainsi en plusieurs frames, sans en ralentir aucune.
///
/// [`GpuMeshes`](crate::rendering::GpuMeshes), [`GpuTextures`](crate::rendering::GpuTextures) et [`GpuMaterials`](crate::rendering::GpuMaterials) s'en servent tout seuls. Pour un autre buffer,
/// créé avec `VK_BUFFER_USAGE_TRANSFER_DST_BIT` :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::RenderFrame;
/// use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
/// use oxydoras_ext_vulkan::toolkit::vk::VkBufferCopy;
///
/// /// Avant `begin_rendering`, et une seule fois. Il reste à poser une barrière avant que le GPU lise `destination`.
/// fn upload(frame: &RenderFrame, content: &[f32], destination: &Buffer) -> Result<(), GameError> {
///     let slice = frame.staging.push(content)?;
///     frame.commands.transfer_buffer_to_buffer(slice.buffer, destination, &VkBufferCopy { src_offset: slice.offset, dst_offset: 0, size: slice.size })?;
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Staging<'a> {
    pub(in crate::rendering) device: &'a Device,
    pub(in crate::rendering) storage: &'a FrameStorage,
    /// En octets, pour toute la frame.
    pub(in crate::rendering) budget: u64,
}

impl<'a> Staging<'a> {
    pub(in crate::rendering) const USAGE: VkBufferUsageFlags = VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT;

    /// 8 Mio par frame : 480 par seconde, à 60 images par seconde.
    pub const DEFAULT_BUDGET: u64 = 8 * 1024 * 1024;

    /// Il faut pouvoir envoyer une ligne de la plus large des textures, sinon elle n'avancerait jamais.
    pub(in crate::rendering) const MIN_BUDGET: u64 = 64 * 1024;

    /// Ce qui reste du budget de la frame, en octets. Un gros envoi doit s'y tenir, et continuer à la frame suivante.
    pub fn remaining(&self) -> u64 {
        self.budget.saturating_sub(self.storage.used())
    }

    /// Copie `values` et dit où elles sont, pour la commande de copie. Leur place commence à un multiple de 256 octets, ce qui convient aussi à
    /// une copie vers une image.
    ///
    /// Accepte tout, même au-delà du budget : c'est à l'appelant de regarder [`remaining`](Self::remaining).
    pub fn push<T: NoUninit>(&self, values: &[T]) -> Result<FrameSlice<'a>, VkError> {
        self.storage.push(self.device, values)
    }
}
