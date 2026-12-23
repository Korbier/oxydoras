use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::descriptor_set_layout::RawDescriptorSetLayout;

#[derive(Debug)]
pub struct DescriptorSetLayout {
    raw_descriptor_set_layout: RawDescriptorSetLayout,
}

impl DescriptorSetLayout {
    pub fn new(device: &Device, bindings: &[VkDescriptorSetLayoutBinding<'static>]) -> Result<Self, VkError> {
        let raw_descriptor_set_layout = RawDescriptorSetLayout::new(device.raw(), bindings, &[])?;

        Ok(Self { raw_descriptor_set_layout })
    }

    /// Les descriptors peuvent rester vides, ou changer après le bind. Le device doit avoir été créé avec
    /// `use_bindless_descriptor`.
    pub fn bindless(device: &Device, bindings: &[VkDescriptorSetLayoutBinding<'static>]) -> Result<Self, VkError> {
        let binding_flags = vec![VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT | VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT; bindings.len()];
        let raw_descriptor_set_layout = RawDescriptorSetLayout::new(device.raw(), bindings, &binding_flags)?;

        Ok(Self { raw_descriptor_set_layout })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_descriptor_set_layout.handle()
    }

    pub fn raw_descriptor_set_layout(&self) -> &RawDescriptorSetLayout {
        &self.raw_descriptor_set_layout
    }

    pub fn bindings(&self) -> &[VkDescriptorSetLayoutBinding<'static>] {
        self.raw_descriptor_set_layout.bindings()
    }
}
