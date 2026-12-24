use std::sync::Arc;
use tracing::trace;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkResult};
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;
use crate::engine::vulkan_context::VulkanContext;
use crate::errors::vk_error::VkError;
use crate::wrappers::descriptor_pool::DescriptorPool;
use crate::wrappers::descriptor_set::DescriptorSet;
use crate::wrappers::descriptor_set_layout::DescriptorSetLayout;
use crate::wrappers::device::Device;

#[derive(Debug, Clone)]
pub struct ManagedDescriptorPoolDescription {
    max_sets: u32,
    pool_sizes: Vec<VkDescriptorPoolSize>,
    enable_update_after_bind: bool,
}

impl ManagedDescriptorPoolDescription {

    pub fn new(
        max_sets: u32,
        pool_sizes: Vec<VkDescriptorPoolSize>,
    ) -> Self {
        Self {
            max_sets,
            pool_sizes,
            enable_update_after_bind: false
        }
    }

    pub fn enable_update_after_bind(mut self) -> Self {
        self.enable_update_after_bind = true;
        self
    }

}

impl Default for ManagedDescriptorPoolDescription {

    fn default() -> Self {
        Self {
            max_sets: 4096,
            pool_sizes: vec![
                VkDescriptorPoolSize {
                    descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER,
                    descriptor_count: 1024,
                },
                VkDescriptorPoolSize {
                    descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,
                    descriptor_count: 1024,
                },
                VkDescriptorPoolSize {
                    descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
                    descriptor_count: 4096,
                },
            ],
            enable_update_after_bind: false
        }
    }

}

#[derive(Debug)]
pub struct ManagedDescriptorPool {
    context: Arc<VulkanContext>,
    descriptor_pool: DescriptorPool
}

impl ManagedDescriptorPool {

    pub fn new(context: Arc<VulkanContext>, description: &ManagedDescriptorPoolDescription) -> Result<Self, VkError> {
        Ok(Self {
            context: context.clone(),
            descriptor_pool: DescriptorPool::new(context.vulkan(), &context.device(), description.max_sets, description.pool_sizes.as_slice(), description.enable_update_after_bind)?
        })
    }

    pub fn descriptor_pool(&self) -> &DescriptorPool {
        &self.descriptor_pool
    }

    pub fn destroy(&self) {
        self.descriptor_pool.destroy(&self.context.vulkan(), &self.context.device());
    }

}

impl ManagedDescriptorPool {

    pub fn allocate_descriptor_set(&self, layout: &DescriptorSetLayout) -> Result<DescriptorSet, VkError> {

        let allocate_info = VkDescriptorSetAllocateInfo {
            descriptor_pool: self.descriptor_pool().handle(),
            descriptor_set_count: 1,
            p_set_layouts: &layout.handle(),
            ..Default::default()
        };

        let mut descriptor_set = DescriptorSet::default();

        let result = self.context.vulkan().vk_vulkan_1_0.vk_allocate_descriptor_sets(&self.context.device().handle(), &allocate_info, &mut descriptor_set.vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        layout.bindings.iter().for_each(|binding| {
            trace!("{} binding={} descriptor_type={:?} stage_flags={:?}", descriptor_set.handle(), binding.binding, binding.descriptor_type, binding.stage_flags);
        });

        Ok(descriptor_set)

    }

    pub fn reset(&self, vk_vulkan: &VkVulkan, vk_device: &Device,) -> Result<(), VkError> {
        vk_vulkan.vk_vulkan_1_0.vk_reset_descriptor_pool(&vk_device.vk_handle, self.descriptor_pool().handle()).into_result()
    }


}