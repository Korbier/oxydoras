//! La mémoire des buffers et des images.
//!
//! Vulkan limite le nombre d'allocations (4096 garanties), et chacune est coûteuse. `Device` réserve donc de gros blocs,
//! que les ressources se partagent. Un bloc est rendu à Vulkan quand sa dernière ressource disparaît.

use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::{Arc, Weak};
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::toolkit::context::physical_device::PhysicalDevice;
use crate::wrappers::device::RawDevice;
use crate::wrappers::device_memory::{RawDeviceMemory, RawDeviceMemoryDescription};

/// La taille d'un bloc, sauf si la mémoire du GPU est petite.
const BLOCK_SIZE: VkDeviceSize = 64 * 1024 * 1024;

/// Un bloc ne prend pas plus d'un huitième de la mémoire du GPU.
const HEAP_PARTS: VkDeviceSize = 8;

/// Vulkan demande un écart (`bufferImageGranularity`) entre ces deux familles quand elles se partagent une mémoire. On leur
/// donne des blocs différents, ce qui évite de le calculer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResourceKind {
    /// Les buffers, et les images `LINEAR`.
    Linear,
    /// Les images `OPTIMAL`.
    Optimal,
}

/// Une portion d'un bloc. Elle redevient libre dans `Drop` : la ressource qui l'occupe doit déjà être détruite.
#[derive(Debug)]
pub(crate) struct MemoryAllocation {
    block: Arc<MemoryBlock>,
    offset: VkDeviceSize,
    size: VkDeviceSize,
}

impl MemoryAllocation {
    pub(crate) fn raw_device_memory(&self) -> &Arc<RawDeviceMemory> {
        &self.block.raw_device_memory
    }

    /// Le début de la portion dans le bloc, en octets.
    pub(crate) fn offset(&self) -> VkDeviceSize {
        self.offset
    }

    /// L'adresse de la portion pour le CPU. La mémoire doit être `HOST_VISIBLE`.
    pub(crate) fn map(&self) -> Result<*mut c_void, VkError> {
        let data = self.block.raw_device_memory.map()?;
        // SAFETY: `map` rend tout le bloc accessible, et la portion est dedans.
        Ok(unsafe { data.byte_add(self.offset as usize) })
    }
}

impl Drop for MemoryAllocation {
    fn drop(&mut self) {
        self.block.free_ranges.borrow_mut().release(self.offset, self.size);
    }
}

#[derive(Debug)]
struct MemoryBlock {
    raw_device_memory: Arc<RawDeviceMemory>,
    memory_type_index: u32,
    kind: ResourceKind,
    free_ranges: RefCell<FreeRanges>,
}

impl MemoryBlock {
    fn new(raw_device: &Arc<RawDevice>, size: VkDeviceSize, memory_type_index: u32, kind: ResourceKind) -> Result<Arc<Self>, VkError> {
        let raw_device_memory = Arc::new(RawDeviceMemory::new(raw_device, &RawDeviceMemoryDescription { size, memory_type_index })?);
        Ok(Arc::new(Self { raw_device_memory, memory_type_index, kind, free_ranges: RefCell::new(FreeRanges::new(size)) }))
    }

    /// `None` s'il ne reste pas assez de place d'un seul tenant.
    fn allocate(self: &Arc<Self>, requirements: &VkMemoryRequirements) -> Option<MemoryAllocation> {
        let offset = self.free_ranges.borrow_mut().take(requirements.size, requirements.alignment)?;
        Some(MemoryAllocation { block: Arc::clone(self), offset, size: requirements.size })
    }
}

/// Les blocs d'un device. Il ne les garde pas en vie : ce sont les ressources qui le font.
#[derive(Debug, Default)]
pub(crate) struct MemoryAllocator {
    blocks: RefCell<Vec<Weak<MemoryBlock>>>,
}

impl MemoryAllocator {
    pub(crate) fn allocate(&self, raw_device: &Arc<RawDevice>, physical_device: &PhysicalDevice, requirements: &VkMemoryRequirements, mut properties: VkMemoryPropertyFlags, kind: ResourceKind) -> Result<MemoryAllocation, VkError> {
        // Avec `HOST_COHERENT`, le GPU voit les écritures du CPU sans `vkFlushMappedMemoryRanges`. Vulkan garantit
        // qu'un type de mémoire ayant les deux existe.
        if properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            properties |= VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
        }
        let memory_type_index = physical_device.find_memory_type(requirements.memory_type_bits, properties)?;

        // Une grande ressource a sa propre mémoire : elle gâcherait la fin d'un bloc.
        let block_size = MemoryAllocator::block_size(physical_device, memory_type_index);
        if requirements.size > block_size / 2 {
            return MemoryAllocator::allocate_alone(raw_device, requirements, memory_type_index, kind);
        }

        let mut blocks = self.blocks.borrow_mut();
        blocks.retain(|block| block.strong_count() > 0);

        let same_blocks = blocks.iter().filter_map(Weak::upgrade).filter(|block| block.memory_type_index == memory_type_index && block.kind == kind);
        if let Some(allocation) = same_blocks.into_iter().find_map(|block| block.allocate(requirements)) {
            return Ok(allocation);
        }

        // S'il n'y a plus la place pour un bloc, il en reste peut-être pour cette seule ressource.
        let Ok(block) = MemoryBlock::new(raw_device, block_size, memory_type_index, kind) else {
            return MemoryAllocator::allocate_alone(raw_device, requirements, memory_type_index, kind);
        };
        blocks.push(Arc::downgrade(&block));
        Ok(block.allocate(requirements).expect("un bloc neuf contient au moins le double"))
    }

    /// Un bloc à la taille de la ressource, que personne d'autre n'utilisera.
    fn allocate_alone(raw_device: &Arc<RawDevice>, requirements: &VkMemoryRequirements, memory_type_index: u32, kind: ResourceKind) -> Result<MemoryAllocation, VkError> {
        let block = MemoryBlock::new(raw_device, requirements.size, memory_type_index, kind)?;
        Ok(block.allocate(requirements).expect("le bloc a la taille demandée"))
    }

    fn block_size(physical_device: &PhysicalDevice, memory_type_index: u32) -> VkDeviceSize {
        let memory_properties = physical_device.raw_physical_device().memory_properties();
        let heap_index = memory_properties.memory_types[memory_type_index as usize].heap_index;
        BLOCK_SIZE.min(memory_properties.memory_heaps[heap_index as usize].size / HEAP_PARTS)
    }
}

/// Les portions libres d'un bloc, triées par position. Deux portions voisines sont toujours réunies.
#[derive(Debug)]
struct FreeRanges {
    ranges: Vec<FreeRange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FreeRange {
    start: VkDeviceSize,
    end: VkDeviceSize,
}

impl FreeRanges {
    fn new(size: VkDeviceSize) -> Self {
        Self { ranges: vec![FreeRange { start: 0, end: size }] }
    }

    /// Prend la première place assez grande, et renvoie son début, multiple de `alignment`.
    fn take(&mut self, size: VkDeviceSize, alignment: VkDeviceSize) -> Option<VkDeviceSize> {
        let (index, start, end) = self.ranges.iter().enumerate().find_map(|(index, range)| {
            let start = range.start.checked_next_multiple_of(alignment)?;
            let end = start.checked_add(size)?;
            (end <= range.end).then_some((index, start, end))
        })?;

        // Ce qui reste avant (à cause de l'alignement) et après la place prise.
        let range = self.ranges[index];
        let rest = [FreeRange { start: range.start, end: start }, FreeRange { start: end, end: range.end }];
        self.ranges.splice(index..=index, rest.into_iter().filter(|range| range.start < range.end));
        Some(start)
    }

    fn release(&mut self, start: VkDeviceSize, size: VkDeviceSize) {
        let mut released = FreeRange { start, end: start + size };
        let index = self.ranges.partition_point(|range| range.start < start);

        let (mut first, mut last) = (index, index);
        if index > 0 && self.ranges[index - 1].end == released.start {
            released.start = self.ranges[index - 1].start;
            first -= 1;
        }
        if index < self.ranges.len() && self.ranges[index].start == released.end {
            released.end = self.ranges[index].end;
            last += 1;
        }
        self.ranges.splice(first..last, [released]);
    }
}

#[cfg(test)]
mod tests {
    use super::{FreeRange, FreeRanges};

    #[test]
    fn decoupe_et_reunit_les_portions() {
        let mut libres = FreeRanges::new(100);
        assert_eq!(libres.take(10, 1), Some(0));
        assert_eq!(libres.take(20, 16), Some(16)); // les octets 10 à 16 restent libres
        assert_eq!(libres.take(6, 2), Some(10)); // et servent ici
        assert_eq!(libres.take(65, 1), None);
        assert_eq!(libres.take(64, 1), Some(36));
        assert!(libres.ranges.is_empty());

        // Rendues dans le désordre : d'abord isolées, puis réunies avec la voisine d'avant, d'après, ou les deux.
        libres.release(16, 20);
        libres.release(0, 10);
        assert_eq!(libres.ranges, [FreeRange { start: 0, end: 10 }, FreeRange { start: 16, end: 36 }]);
        libres.release(36, 64);
        assert_eq!(libres.ranges, [FreeRange { start: 0, end: 10 }, FreeRange { start: 16, end: 100 }]);
        libres.release(10, 6);
        assert_eq!(libres.ranges, [FreeRange { start: 0, end: 100 }]);
    }
}
