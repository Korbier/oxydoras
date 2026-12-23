use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkMemoryMapFlags, VkMemoryPropertyFlags};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::buffer::{RawBuffer, RawBufferDescription};
use crate::wrappers::device::RawDevice;
use crate::wrappers::device_memory::{RawDeviceMemory, RawDeviceMemoryDescription};

/// Un buffer et sa mémoire.
///
/// `raw_buffer` garde sa mémoire en vie : l'ordre des champs ne compte pas.
#[derive(Debug)]
pub struct Buffer {
    raw_device: Arc<RawDevice>,
    raw_buffer: RawBuffer,
    raw_device_memory: Arc<RawDeviceMemory>,

    /// L'adresse donnée par `map`. Valable seulement si `mapped`.
    data: *mut c_void,
    mapped: bool,
}

impl Buffer {
    pub fn new(device: &Device, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
        let raw_device = Arc::clone(device.raw());
        let mut raw_buffer = RawBuffer::new(&raw_device, buffer_description)?;
        let raw_device_memory = Buffer::allocate(device, &mut raw_buffer)?;

        Ok(Self { raw_device, raw_buffer, raw_device_memory, data: ptr::null_mut(), mapped: false })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_buffer.handle()
    }

    pub fn raw_buffer(&self) -> &RawBuffer {
        &self.raw_buffer
    }

    pub fn raw_device_memory(&self) -> &RawDeviceMemory {
        &self.raw_device_memory
    }

    /// Rend la mémoire accessible au CPU, jusqu'à la destruction du buffer. Elle doit être `HOST_VISIBLE`.
    pub fn map(&mut self) -> Result<(), VkError> {
        if self.mapped {
            return Ok(());
        }

        if !self.raw_buffer.memory_properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            return Err(VkError::BufferNotHostVisible);
        }

        // SAFETY: la mémoire appartient à ce buffer, fait au moins cette taille, et n'est pas déjà mappée : `data` serait non nul.
        let result = unsafe { self.raw_device.vulkan().v1_0().vk_map_memory(&self.raw_device.vk_handle, self.raw_device_memory.handle(), 0, self.raw_buffer.size(), VkMemoryMapFlags::default(), &mut self.data) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        self.mapped = true;

        Ok(())
    }

    pub fn unmap(&mut self) {
        if !self.mapped {
            return;
        }

        // SAFETY: la mémoire est mappée, et `data` n'est plus lu ensuite.
        unsafe { self.raw_device.vulkan().v1_0().vk_unmap_memory(&self.raw_device.vk_handle, self.raw_device_memory.handle()) };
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
}

impl Buffer {
    fn allocate(device: &Device, raw_buffer: &mut RawBuffer) -> Result<Arc<RawDeviceMemory>, VkError> {
        // Avec `HOST_COHERENT`, le GPU voit les écritures du CPU sans `vkFlushMappedMemoryRanges`. Vulkan garantit
        // qu'un type de mémoire ayant les deux existe.
        let mut memory_properties = raw_buffer.memory_properties;
        if memory_properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            memory_properties |= VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
        }

        let requirements = &raw_buffer.memory_requirements;
        let memory_type_index = device.physical_device().find_memory_type(requirements.memory_type_bits, memory_properties)?;
        let raw_device_memory = Arc::new(RawDeviceMemory::new(device.raw(), &RawDeviceMemoryDescription { size: requirements.size, memory_type_index })?);

        raw_buffer.bind(&raw_device_memory)?;

        Ok(raw_device_memory)
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        if self.mapped {
            // SAFETY: la mémoire est mappée, et `data` n'est plus lu ensuite.
            unsafe { self.raw_device.vulkan().v1_0().vk_unmap_memory(&self.raw_device.vk_handle, self.raw_device_memory.handle()) };
        }
    }
}
