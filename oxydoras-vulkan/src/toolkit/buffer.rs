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
}

impl Buffer {
    pub fn new(device: &Device, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
        let raw_device = Arc::clone(device.raw());
        let raw_buffer = RawBuffer::new(raw_device.vulkan(), &raw_device, buffer_description)?;

        match Buffer::allocate(device, &raw_buffer) {
            Ok(raw_device_memory) => Ok(Self { raw_device, raw_buffer, raw_device_memory }),
            Err(error) => {
                raw_buffer.destroy(raw_device.vulkan(), &raw_device);
                Err(error)
            }
        }
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_buffer.handle()
    }

    pub fn raw(&self) -> &RawBuffer {
        &self.raw_buffer
    }

    pub fn raw_device_memory(&self) -> &RawDeviceMemory {
        &self.raw_device_memory
    }
}

/// Provisoire : à retirer quand `RawBuffer` aura son propre `Drop`. La mémoire est libérée ensuite, avec les champs.
impl Drop for Buffer {
    fn drop(&mut self) {
        self.raw_buffer.destroy(self.raw_device.vulkan(), &self.raw_device);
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
