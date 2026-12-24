use crate::binding::vk_vulkan_1_0::vk_descriptor_buffer_info::VkDescriptorBufferInfo;
use crate::binding::vk_vulkan_1_0::vk_descriptor_image_info::VkDescriptorImageInfo;
use crate::wrappers::buffer::Buffer;

pub enum DescriptorResourceInfo {
    Buffer(VkDescriptorBufferInfo),
    Image(VkDescriptorImageInfo),
}

pub trait DescriptorSetLinkable {
    fn descriptor_info(&self) -> DescriptorResourceInfo;
}

impl DescriptorSetLinkable for Buffer {
    fn descriptor_info(&self) -> DescriptorResourceInfo {
        DescriptorResourceInfo::Buffer(
            VkDescriptorBufferInfo {
                buffer: self.handle(),
                offset: 0,
                range: self.requested_size,
            }
        )
    }
}
