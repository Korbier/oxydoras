pub struct DescriptorsetLayout {
    raw_descriptorset_layout: RawDescriptorSetLayout,    
}

impl DescriptorsetLayout {

    pub fn new(vk_vulkan: &VkVulkan, device: &RawDevice, bindings: &[VkDescriptorSetLayoutBinding<'static>]) -> Result<Self, VkError> {
        let raw_descriptorset_layout = RawDescriptorSetLayout::new(vk_vulkan, device, bindings, &[])?;
        Ok(Self { raw_descriptorset_layout })
    }

    pub fn bindless(vk_vulkan: &VkVulkan, device: &RawDevice, bindings: &[VkDescriptorSetLayoutBinding<'static>]) -> Result<Self, VkError> {
        let raw_descriptorset_layout = RawDescriptorSetLayout::bindless(
            vk_vulkan, device, bindings, 
            vec![VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT | VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT; bindings.len()]
        )?;
        Ok(Self { raw_descriptorset_layout })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_descriptorset_layout.handle()
    }

    pub fn bindings(&self) -> &[VkDescriptorSetLayoutBinding<'static>] {
        self.raw_descriptorset_layout.bindings()
    }

}