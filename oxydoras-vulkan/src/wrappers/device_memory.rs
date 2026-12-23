struct RawDeviceMemory {
    vulkan: VkVulkan,
    vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

impl RawDeviceMemory {
    
    pub fn new(vulkan: &VkVulkan, device: &Arc<RawDevice>, memory_requirements: &VkMemoryRequirements, memory_properties: VkMemoryPropertyFlags) -> Result<Self, VkError> {
       
        let memory_type_index = RawDeviceMemory::find_memory_type_index(vulkan, &device, memory_requirements.memory_type_bits, memory_properties)
            .ok_or(VkError::NoSuitableMemoryTypeFound)?;

        let allocate_info = VkMemoryAllocateInfo::default()
            .allocation_size(memory_requirements.size)
            .memory_type_index(memory_type_index);

        let mut vk_handle = VkNonDispatchableHandle::null();
        let result = vulkan.v1_0().vk_allocate_memory(&device.vk_handle, &allocate_info, &mut vk_handle);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vulkan: vulkan.clone(), vk_handle, device: Arc::clone(device) })

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

}

impl Drop for RawDeviceMemory {
    fn drop(&mut self) {
        self.vulkan.v1_0().vk_free_memory(&self.device.vk_handle, self.vk_handle);
    }
}

