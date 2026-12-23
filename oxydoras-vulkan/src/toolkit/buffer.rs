use std::ffi::c_void;
use std::{ptr, slice};
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::toolkit::memory::{MemoryAllocation, ResourceKind};
use crate::wrappers::buffer::{RawBuffer, RawBufferDescription};
use crate::wrappers::device_memory::RawDeviceMemory;

/// Un buffer et sa mémoire, une portion d'un bloc partagé avec d'autres ressources.
///
/// L'ordre des champs compte : Rust détruit `raw_buffer` d'abord, puis `allocation` rend la portion.
#[derive(Debug)]
pub struct Buffer {
    raw_buffer: RawBuffer,
    allocation: MemoryAllocation,

    /// L'adresse donnée par `map`. Valable seulement si `mapped`.
    data: *mut c_void,
    mapped: bool,
}

impl Buffer {
    pub fn new(device: &Device, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
        let mut raw_buffer = RawBuffer::new(device.raw(), buffer_description)?;
        let allocation = device.allocate_memory(raw_buffer.memory_requirements(), buffer_description.memory_properties, ResourceKind::Linear)?;
        raw_buffer.bind(allocation.raw_device_memory(), allocation.offset())?;

        Ok(Self { raw_buffer, allocation, data: ptr::null_mut(), mapped: false })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_buffer.handle()
    }

    pub fn raw_buffer(&self) -> &RawBuffer {
        &self.raw_buffer
    }

    /// Partagée avec d'autres ressources : ce buffer n'en occupe qu'une portion, à partir de `memory_offset`.
    pub fn raw_device_memory(&self) -> &RawDeviceMemory {
        self.allocation.raw_device_memory()
    }

    pub fn memory_offset(&self) -> VkDeviceSize {
        self.allocation.offset()
    }

    /// Rend le buffer accessible au CPU, jusqu'à sa destruction. Sa mémoire doit être `HOST_VISIBLE`.
    pub fn map(&mut self) -> Result<(), VkError> {
        if self.mapped {
            return Ok(());
        }

        if !self.raw_buffer.memory_properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            return Err(VkError::BufferNotHostVisible);
        }

        self.data = self.allocation.map()?;
        self.mapped = true;

        Ok(())
    }

    /// Interdit les lectures et les écritures jusqu'au prochain `map`. Le bloc de mémoire reste mappé, car d'autres buffers
    /// peuvent s'en servir : cela ne coûte rien.
    pub fn unmap(&mut self) {
        self.data = ptr::null_mut();
        self.mapped = false;
    }

    pub fn write<T: Copy>(&mut self, slice: &[T]) -> Result<(), VkError> {
        self.write_at(0, slice)
    }

    /// `offset` est en octets.
    pub fn write_at<T: Copy>(&mut self, offset: VkDeviceSize, data: &[T]) -> Result<(), VkError> {
        if !self.mapped {
            return Err(VkError::BufferNotMapped);
        }

        let size = self.raw_buffer.size();
        let write_size = size_of_val(data);
        if offset.checked_add(write_size as VkDeviceSize).is_none_or(|end| end > size) {
            return Err(VkError::BufferWriteOutOfBounds { offset: offset as usize, write_size, buffer_size: size as usize });
        }

        // SAFETY: `map` a rendu accessibles `size` octets à partir de `self.data`, et le test ci-dessus garantit que
        // la copie n'en sort pas. Copier des octets n'exige aucun alignement.
        unsafe { ptr::copy_nonoverlapping(data.as_ptr().cast::<u8>(), self.data.cast::<u8>().add(offset as usize), write_size) };

        Ok(())
    }

    /// Copie le contenu du buffer. Si le GPU y écrit, il doit avoir fini.
    pub fn read(&self) -> Result<Vec<u8>, VkError> {
        if !self.mapped {
            return Err(VkError::BufferNotMapped);
        }

        // SAFETY: `map` a rendu accessibles `size` octets à partir de `self.data`, et n'importe quel octet est un `u8` valide.
        Ok(unsafe { slice::from_raw_parts(self.data.cast::<u8>(), self.raw_buffer.size() as usize) }.to_vec())
    }
}
