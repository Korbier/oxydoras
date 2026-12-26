use std::ffi::c_void;
use std::sync::Arc;
use std::{ptr, slice};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::{MemoryAccess, RawAllocation, RawBuffer};

pub use crate::wrappers::RawBufferDescription as BufferDescription;

/// Un buffer et sa mémoire, une portion d'un bloc partagé avec d'autres ressources.
#[derive(Debug)]
pub struct Buffer {
    raw_buffer: RawBuffer,
    raw_allocation: Arc<RawAllocation>,

    /// L'adresse donnée par `map`. Valable seulement si `mapped`.
    data: *mut c_void,
    mapped: bool,
}

impl Buffer {
    pub fn new(device: &Device, buffer_description: &BufferDescription, memory_access: MemoryAccess) -> Result<Self, VkError> {
        let (raw_buffer, raw_allocation) = RawBuffer::with_allocator(device.raw_allocator(), buffer_description, memory_access)?;
        Ok(Self { raw_buffer, raw_allocation, data: ptr::null_mut(), mapped: false })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_buffer.handle()
    }

    pub fn raw(&self) -> &RawBuffer {
        &self.raw_buffer
    }

    /// En octets, celle demandée à la création.
    pub fn size(&self) -> VkDeviceSize {
        self.raw_buffer.size()
    }

    /// La portion de mémoire que ce buffer occupe.
    pub fn raw_allocation(&self) -> &RawAllocation {
        &self.raw_allocation
    }

    /// Rend le buffer accessible au CPU, jusqu'à sa destruction. Il faut l'accès `CpuWrite` ou `CpuRead`.
    pub fn map(&mut self) -> Result<(), VkError> {
        if self.mapped {
            return Ok(());
        }

        self.data = self.raw_allocation.map()?;
        self.mapped = true;

        Ok(())
    }

    /// Interdit les lectures et les écritures jusqu'au prochain `map`. Le bloc de mémoire reste mappé, car d'autres buffers
    /// peuvent s'en servir : cela ne coûte rien.
    pub fn unmap(&mut self) {
        self.data = ptr::null_mut();
        self.mapped = false;
    }

    /// Le GPU ne doit pas être en train de lire ce qui est remplacé.
    pub fn write<T: Copy>(&self, slice: &[T]) -> Result<(), VkError> {
        self.write_at(0, slice)
    }

    /// `offset` est en octets.
    pub fn write_at<T: Copy>(&self, offset: VkDeviceSize, data: &[T]) -> Result<(), VkError> {
        if !self.mapped {
            return Err(VkError::BufferNotMapped);
        }

        let size = self.raw_buffer.size();
        let write_size = size_of_val(data);
        if !self.contains(offset, write_size as VkDeviceSize) {
            return Err(VkError::BufferWriteOutOfBounds { offset: offset as usize, write_size, buffer_size: size as usize });
        }

        // SAFETY: `map` a rendu accessibles `size` octets à partir de `self.data`, et le test ci-dessus garantit que
        // la copie n'en sort pas. Copier des octets n'exige aucun alignement. Aucune référence Rust ne désigne cette mémoire, d'où
        // `&self` : `read` en rend une copie, et un `Buffer` ne se partage pas entre threads.
        unsafe { ptr::copy_nonoverlapping(data.as_ptr().cast::<u8>(), self.data.cast::<u8>().add(offset as usize), write_size) };

        Ok(())
    }

    /// Enchaîne `map` et `write`, pour remplir un buffer qui vient d'être créé. Le buffer reste accessible ensuite, même si
    /// l'écriture est refusée parce qu'elle déborde.
    pub fn map_and_write<T: Copy>(&mut self, data: &[T]) -> Result<(), VkError> {
        self.map()?;
        self.write(data)
    }

    /// Copie le contenu du buffer. Si le GPU y écrit, il doit avoir fini.
    ///
    /// Avec l'accès `CpuWrite`, la lecture peut être très lente : préférer `CpuRead`.
    pub fn read(&self) -> Result<Vec<u8>, VkError> {
        if !self.mapped {
            return Err(VkError::BufferNotMapped);
        }

        // SAFETY: `map` a rendu accessibles `size` octets à partir de `self.data`, et n'importe quel octet est un `u8` valide.
        Ok(unsafe { slice::from_raw_parts(self.data.cast::<u8>(), self.raw_buffer.size() as usize) }.to_vec())
    }

    /// Les `size` octets à partir de `offset` sont-ils dans le buffer ?
    pub(crate) fn contains(&self, offset: VkDeviceSize, size: VkDeviceSize) -> bool {
        offset.checked_add(size).is_some_and(|end| end <= self.raw_buffer.size())
    }

    /// Vérifie qu'une copie faite par le GPU reste dans le buffer.
    pub(crate) fn check_copy(&self, offset: VkDeviceSize, copy_size: VkDeviceSize) -> Result<(), VkError> {
        if self.contains(offset, copy_size) {
            Ok(())
        } else {
            Err(VkError::BufferCopyOutOfBounds { offset, copy_size, buffer_size: self.raw_buffer.size() })
        }
    }
}
