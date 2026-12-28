use std::cell::{Cell, OnceCell};
use bytemuck::NoUninit;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::{DescriptorResource, DescriptorSetLinkable};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::VkBufferUsageFlags;
use tracing::trace;

/// Des données écrites dans [`FrameArena`](crate::rendering::FrameArena) ou [`Staging`](crate::rendering::Staging). Valable pendant cette frame seulement, et le compilateur le vérifie.
///
/// Celles de l'arène se donnent à [`DescriptorSet::link`](oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet::link) comme un buffer. Pour des sommets ou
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

/// Ce que le CPU écrit pendant une frame en vol, à la suite, et que le moteur vide quand le GPU a fini de le lire. [`FrameArena`] et
/// [`Staging`] ont chacun le leur.
///
/// Un seul buffer en général, plusieurs pendant une frame où il a fallu agrandir.
///
/// [`FrameArena`]: crate::rendering::FrameArena
/// [`Staging`]: crate::rendering::Staging
#[derive(Debug)]
pub(in crate::rendering) struct FrameStorage {
    /// Pour les journaux.
    name: &'static str,
    usage: VkBufferUsageFlags,
    first: Block,

    /// Depuis combien de frames l'essentiel du buffer ne sert plus, et ce qu'elles ont utilisé au plus.
    quiet_frames: u32,
    quiet_peak: u64,
}

impl FrameStorage {
    pub(in crate::rendering) const ALIGNMENT: u64 = 256;
    pub(in crate::rendering) const INITIAL_SIZE: u64 = 64 * 1024;

    /// Après autant de frames avec un buffer trop grand, il est remplacé par un plus petit. Assez pour ne pas agrandir et réduire sans cesse.
    const FRAMES_BEFORE_SHRINKING: u32 = 120;

    pub(in crate::rendering) fn new(device: &Device, name: &'static str, usage: VkBufferUsageFlags) -> Result<Self, VkError> {
        Ok(Self { name, usage, first: Block::new(device, usage, Self::INITIAL_SIZE)?, quiet_frames: 0, quiet_peak: 0 })
    }

    /// Ce que la frame a déjà pris, en octets.
    pub(in crate::rendering) fn used(&self) -> u64 {
        self.first.total_used()
    }

    pub(in crate::rendering) fn push<T: NoUninit>(&self, device: &Device, values: &[T]) -> Result<FrameSlice<'_>, VkError> {
        let size = size_of_val(values) as u64;
        // Même vide, une liste a une place : un shader peut alors la recevoir, et n'y lit rien.
        let reserved = size.max(1).next_multiple_of(Self::ALIGNMENT);

        let mut block = &self.first;
        let offset = loop {
            if let Some(offset) = block.reserve(reserved) {
                break offset;
            }
            block = self.next_block(device, block, reserved)?;
        };
        block.buffer.write_at(offset, values)?;
        Ok(FrameSlice { buffer: &block.buffer, offset, size })
    }

    /// Le buffer qui suit `block`, créé au besoin : deux fois plus grand au moins, et assez pour contenir aussi `block` à la prochaine frame.
    fn next_block<'a>(&self, device: &Device, block: &'a Block, size: u64) -> Result<&'a Block, VkError> {
        if block.next.get().is_none() {
            let next = Block::new(device, self.usage, block.buffer.size() + size.max(block.buffer.size()))?;
            trace!("{} : nouveau buffer de {} Kio", self.name, next.buffer.size() / 1024);
            // `set` échoue seulement si la place est prise, et elle vient d'être trouvée vide.
            let _ = block.next.set(Box::new(next));
        }
        Ok(block.next.get().expect("créé juste au-dessus"))
    }

    /// Reprend au début. Le GPU doit avoir fini de lire.
    ///
    /// S'il y a plusieurs buffers, seul le dernier, qui est le plus grand, est gardé : la taille se règle ainsi en quelques frames.
    /// Une frame exceptionnelle ne garde pas sa mémoire pour toujours : voir `shrink_if_oversized`.
    pub(in crate::rendering) fn reset(&mut self, device: &Device) -> Result<(), VkError> {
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
        if size <= Self::INITIAL_SIZE || used > size / 4 {
            (self.quiet_frames, self.quiet_peak) = (0, 0);
            return Ok(());
        }

        self.quiet_frames += 1;
        self.quiet_peak = self.quiet_peak.max(used);
        if self.quiet_frames >= Self::FRAMES_BEFORE_SHRINKING {
            // Le double de ce qui a servi : la moitié de la taille actuelle au plus.
            let size = (self.quiet_peak * 2).max(Self::INITIAL_SIZE);
            self.first = Block::new(device, self.usage, size)?;
            (self.quiet_frames, self.quiet_peak) = (0, 0);
            trace!("{} : buffer ramené à {} Kio", self.name, size / 1024);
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
    fn new(device: &Device, usage: VkBufferUsageFlags, size: u64) -> Result<Self, VkError> {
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
}
