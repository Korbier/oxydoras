use std::cell::{Cell, OnceCell};
use bytemuck::NoUninit;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_vulkan::toolkit::context::device::Device;
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_set_linkable::{DescriptorResource, DescriptorSetLinkable};
use oxydoras_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_vulkan::toolkit::vk::VkBufferUsageFlags;
use tracing::trace;

/// Ce que le CPU envoie au GPU pour une seule frame : caméra, position des objets, sommets d'une interface...
///
/// Tout s'écrit à la suite, dans un seul buffer. Chaque frame en vol a le sien, et le moteur le vide quand le GPU a fini de le lire :
/// il n'y a ni buffer à créer à chaque frame, ni risque de modifier ce que le GPU est en train de lire.
///
/// Le [`Renderer`](crate::render::Renderer) la reçoit dans [`RenderFrame::arena`](crate::render::RenderFrame::arena) :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::render::RenderFrame;
/// use oxydoras_vulkan::toolkit::descriptor_set::DescriptorSet;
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
/// Ce qui ne change pas, comme un mesh ou une texture, n'a rien à faire ici : il serait recopié à chaque frame.
#[derive(Debug, Clone, Copy)]
pub struct FrameArena<'a> {
    pub(super) device: &'a Device,
    pub(super) storage: &'a FrameStorage,
}

impl<'a> FrameArena<'a> {
    /// Le plus grand écart que Vulkan laisse un GPU exiger entre deux uniform buffers, ou entre deux storage buffers.
    pub const ALIGNMENT: u64 = 256;

    /// La taille de départ du buffer, en octets. Assez pour un millier de matrices.
    pub const INITIAL_SIZE: u64 = 64 * 1024;

    /// Copie `values` et dit où elles sont. Le buffer grandit s'il le faut.
    ///
    /// Regrouper ce qui va ensemble : mille matrices en un seul appel se suivent, alors que mille appels les espacent de
    /// [`ALIGNMENT`](Self::ALIGNMENT) octets.
    ///
    /// `NoUninit` refuse à la compilation un type avec des octets de remplissage, dont les champs seraient décalés dans le shader. Pour
    /// un type du jeu : `#[repr(C)]` et `#[derive(Clone, Copy, bytemuck::NoUninit)]`. Les vecteurs et les matrices de glam conviennent.
    pub fn push<T: NoUninit>(&self, values: &[T]) -> Result<FrameSlice<'a>, VkError> {
        let size = size_of_val(values) as u64;
        // Même vide, une liste a une place : un shader peut alors la recevoir, et n'y lit rien.
        let reserved = size.max(1).next_multiple_of(Self::ALIGNMENT);

        let mut block = &self.storage.first;
        let offset = loop {
            if let Some(offset) = block.reserve(reserved) {
                break offset;
            }
            block = block.next_or_create(self.device, reserved)?;
        };
        block.buffer.write_at(offset, values)?;
        Ok(FrameSlice { buffer: &block.buffer, offset, size })
    }
}

/// Des données écrites dans [`FrameArena`]. Valable pendant cette frame seulement, et le compilateur le vérifie.
///
/// Se donne à [`DescriptorSet::link`](oxydoras_vulkan::toolkit::descriptor_set::DescriptorSet::link) comme un buffer. Pour des sommets ou
/// des indices, passer `buffer` et `offset` au command buffer.
#[derive(Debug, Clone, Copy)]
pub struct FrameSlice<'a> {
    pub buffer: &'a Buffer,

    /// En octets, depuis le début de `buffer`.
    pub offset: u64,

    /// En octets.
    pub size: u64,
}

impl DescriptorSetLinkable for FrameSlice<'_> {
    fn descriptor_resource(&self) -> Result<DescriptorResource<'_>, VkError> {
        // Vulkan interdit de lier une partie vide.
        Ok(DescriptorResource::Buffer { buffer: self.buffer, offset: self.offset, size: self.size.max(4) })
    }
}

/// Les buffers d'une frame en vol : un seul en général, plusieurs pendant une frame où il a fallu agrandir.
#[derive(Debug)]
pub(super) struct FrameStorage {
    first: Block,

    /// Depuis combien de frames l'essentiel du buffer ne sert plus, et ce qu'elles ont utilisé au plus.
    quiet_frames: u32,
    quiet_peak: u64,
}

impl FrameStorage {
    /// Après autant de frames avec un buffer trop grand, il est remplacé par un plus petit. Assez pour ne pas agrandir et réduire sans cesse.
    const FRAMES_BEFORE_SHRINKING: u32 = 120;

    pub(super) fn new(device: &Device) -> Result<Self, VkError> {
        Ok(Self { first: Block::new(device, FrameArena::INITIAL_SIZE)?, quiet_frames: 0, quiet_peak: 0 })
    }

    /// Reprend au début. Le GPU doit avoir fini de lire.
    ///
    /// S'il y a plusieurs buffers, seul le dernier, qui est le plus grand, est gardé : la taille se règle ainsi en quelques frames.
    /// Une frame exceptionnelle ne garde pas sa mémoire pour toujours : voir `shrink_if_oversized`.
    pub(super) fn reset(&mut self, device: &Device) -> Result<(), VkError> {
        let used = self.first.total_used();
        while let Some(next) = self.first.next.take() {
            self.first = *next;
        }
        self.first.used.set(0);
        self.shrink_if_oversized(device, used)
    }

    /// `used` : ce que la dernière frame a utilisé.
    fn shrink_if_oversized(&mut self, device: &Device, used: u64) -> Result<(), VkError> {
        let size = self.first.buffer.size();
        if size <= FrameArena::INITIAL_SIZE || used > size / 4 {
            (self.quiet_frames, self.quiet_peak) = (0, 0);
            return Ok(());
        }

        self.quiet_frames += 1;
        self.quiet_peak = self.quiet_peak.max(used);
        if self.quiet_frames >= Self::FRAMES_BEFORE_SHRINKING {
            // Le double de ce qui a servi : la moitié de la taille actuelle au plus.
            let size = (self.quiet_peak * 2).max(FrameArena::INITIAL_SIZE);
            self.first = Block::new(device, size)?;
            (self.quiet_frames, self.quiet_peak) = (0, 0);
            trace!("Données de la frame : buffer ramené à {} Kio", size / 1024);
        }
        Ok(())
    }
}

/// Un buffer, et le suivant s'il n'a pas suffi. Ce qui est déjà écrit ne change pas de place : des commandes le désignent peut-être.
#[derive(Debug)]
struct Block {
    buffer: Buffer,
    used: Cell<u64>,
    next: OnceCell<Box<Block>>,
}

impl Block {
    fn new(device: &Device, size: u64) -> Result<Self, VkError> {
        // Tout ce qu'une frame peut avoir à envoyer, copies vers une image ou un autre buffer comprises.
        let usage = VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_STORAGE_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT;
        let mut buffer = Buffer::new(device, &BufferDescription::new(size, usage), MemoryAccess::CpuWrite)?;
        buffer.map()?;
        Ok(Self { buffer, used: Cell::new(0), next: OnceCell::new() })
    }

    /// En octets, buffers suivants compris.
    fn total_used(&self) -> u64 {
        self.used.get() + self.next.get().map_or(0, |next| next.total_used())
    }

    /// `None` s'il ne reste pas assez de place.
    fn reserve(&self, size: u64) -> Option<u64> {
        let offset = self.used.get();
        let end = offset + size;
        (end <= self.buffer.size()).then(|| {
            self.used.set(end);
            offset
        })
    }

    /// Le buffer suivant, créé au besoin : deux fois plus grand au moins, et assez pour contenir aussi celui-ci à la prochaine frame.
    fn next_or_create(&self, device: &Device, size: u64) -> Result<&Block, VkError> {
        if self.next.get().is_none() {
            let next = Block::new(device, self.buffer.size() + size.max(self.buffer.size()))?;
            trace!("Données de la frame : nouveau buffer de {} Kio", next.buffer.size() / 1024);
            // `set` échoue seulement si la place est prise, et elle vient d'être trouvée vide.
            let _ = self.next.set(Box::new(next));
        }
        Ok(self.next.get().expect("créé juste au-dessus"))
    }
}
