use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::buffer::{RawBuffer, RawBufferDescription};
use crate::wrappers::device::RawDevice;
use crate::wrappers::device_memory::{RawDeviceMemory, RawDeviceMemoryDescription};

/// Un buffer et sa mémoire.
#[derive(Debug)]
pub struct Buffer {
    raw_device: Arc<RawDevice>,
    raw_buffer: RawBuffer,
    raw_device_memory: RawDeviceMemory,
    mapped: bool,
}

impl Buffer {
   
    pub fn new(device: &Device, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
        
        let raw_device = Arc::clone(device.raw());
        let raw_buffer = RawBuffer::new(raw_device.vulkan(), &raw_device, buffer_description)?;

        match Buffer::allocate(device, &raw_buffer) {
            Ok(raw_device_memory) => Ok(Self { raw_device, raw_buffer, raw_device_memory, mapped: false }),
            Err(error) => {
                raw_buffer.destroy(raw_device.vulkan(), &raw_device);
                Err(error)
            }
        }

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

    pub fn map(&mut self) -> Result<(), VkError> {
       
        if self.mapped {
            return Ok(());
        }

        let result = self.raw_device.vulkan().v1_0().vk_map_memory(&self.raw_device.vk_handle, self.raw_device_memory.handle(), 0, self.raw_buffer.size(), VkMemoryMapFlags::default(), &mut self.raw_buffer.data);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        self.mapped = true;

        Ok(())

    }

    pub fn write<T: Copy>(&mut self, slice: &[T]) -> Result<(), VkError> {
        self.write_at(0, slice)
    }

    pub fn write_at<T: Copy>(&mut self, offset: u32, data: &[T]) -> Result<(), VkError> {
       
        if !self.mapped {
            return Err(VkError::BufferNotMapped);
        }

        let write_size = std::mem::size_of_val(data);
        if offset as usize + write_size > self.size as usize {
            return Err(VkError::BufferWriteOutOfBounds { offset: offset as usize, write_size, buffer_size: self.size as usize });
        }

        // SAFETY: self.data is a valid host-visible mapped pointer (self.mapped == true),
        // and the bounds check above guarantees offset + write_size <= self.size.
        unsafe {
            let ptr = self.raw_buffer.data.cast::<u8>().add(offset as _).cast::<T>();
            let dst = slice::from_raw_parts_mut(ptr, data.len());
            dst.copy_from_slice(data);
        }

        Ok(())

    }
}

impl Buffer {
  
    fn allocate(device: &Device, raw_buffer: &RawBuffer) -> Result<RawDeviceMemory, VkError> {
        let requirements = &raw_buffer.memory_requirements;
        let memory_type_index = device.raw_physical_device().find_memory_type(requirements.memory_type_bits, raw_buffer.memory_properties)?;
        let raw_device_memory = RawDeviceMemory::new(device.raw(), &RawDeviceMemoryDescription { size: requirements.size, memory_type_index })?;

        raw_buffer.bind(device.raw(), &raw_device_memory)?;

        Ok(raw_device_memory)
    }

}

impl Drop for Buffer {
    fn drop(&mut self) {
        if self.mapped {
            self.raw_device.vulkan().v1_0().vk_unmap_memory(&self.raw_device.vk_handle, self.raw_device_memory.handle());
        }
    }
}