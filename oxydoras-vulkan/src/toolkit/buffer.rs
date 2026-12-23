pub struct Buffer {
    pub raw_buffer: RawBuffer,
    pub raw_device_memory: RawDeviceMemory,
}

impl Buffer {
    
    pub fn new(vk_vulkan: &VkVulkan, vk_device: &RawDevice, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
       
        let raw_buffer = RawBuffer::new(vk_vulkan, vk_device, buffer_description)?;
        let raw_device_memory = RawDeviceMemory::new(vk_vulkan, &Arc::new(vk_device.clone()), &raw_buffer.memory_requirements, buffer_description.memory_properties)?;

        Ok(Self { raw_buffer, raw_device_memory })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_buffer.handle()
    }

}

