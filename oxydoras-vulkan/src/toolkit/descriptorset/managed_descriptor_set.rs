use std::sync::Arc;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkImageLayout};
use crate::binding::vk_vulkan_1_0::vk_descriptor_image_info::VkDescriptorImageInfo;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_write_descriptor_set::VkWriteDescriptorSet;
use crate::engine::descriptor_set::descriptor_set_linkable::{DescriptorResourceInfo, DescriptorSetLinkable};
use crate::engine::descriptor_set::managed_descriptor_pool::ManagedDescriptorPool;
use crate::engine::image::image_view_resource_trait::ImageViewResourceTrait;
use crate::engine::vulkan_context::VulkanContext;
use crate::errors::vk_error::VkError;
use crate::wrappers::descriptor_set::DescriptorSet;
use crate::wrappers::descriptor_set_layout::DescriptorSetLayout;
use crate::wrappers::sampler::Sampler;

#[derive(Debug, Clone, Copy)]
pub struct LayoutBinding {
    pub binding: u32,
    pub descriptor_type: VkDescriptorType,
    pub descriptor_count: u32,
    pub stage_flags: VkShaderStageFlags,
}

impl LayoutBinding {
    pub fn new(binding: u32, descriptor_type: VkDescriptorType, stage_flags: VkShaderStageFlags ) -> Self {
        LayoutBinding {
            binding,
            descriptor_type,
            stage_flags,
            descriptor_count: 1,
        }
    }

    pub fn with_descriptor_count(mut self, descriptor_count: u32) -> Self {
        self.descriptor_count = descriptor_count;
        self
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ManagedDescriptorSetsDescription<'a> {
    pub bindings: &'a [LayoutBinding],
    pub enable_bindless: bool,
}

impl Default for ManagedDescriptorSetsDescription<'_> {
    fn default() -> Self {
        ManagedDescriptorSetsDescription {
            bindings: &[],
            enable_bindless: false,
        }
    }
}

#[derive(Debug)]
pub struct ManagedDescriptorSet {
    context: Arc<VulkanContext>,
    descriptor_set_layout: DescriptorSetLayout,
    descriptor_set: DescriptorSet,
}

impl ManagedDescriptorSet {

    pub fn new(context: Arc<VulkanContext>, descriptor_pool: &ManagedDescriptorPool, description: &ManagedDescriptorSetsDescription) -> Result<Self, VkError> {

        let layout = ManagedDescriptorSet::create_layout(&context, description)?;

        let descriptor_set = match descriptor_pool.allocate_descriptor_set(&layout) {
            Ok(descriptor_set) => descriptor_set,
            Err(err) => {
                println!("Failed to allocate descriptor set: {:?}", err);
                // The layout was already created; it must be destroyed here since we return
                // before it can be owned by a ManagedDescriptorSet (whose destroy() releases it).
                layout.destroy(context.vulkan(), context.device());
                return Err(err);
            }
        };

        Ok(Self {
            context: context.clone(),
            descriptor_set,
            descriptor_set_layout: layout,
        })

    }

    fn vulkan(&self) -> &VkVulkan {
        self.context.vulkan()
    }

    pub fn descriptor_set(&self) -> &DescriptorSet {
        &self.descriptor_set
    }

    pub fn descriptor_set_layout(&self) -> &DescriptorSetLayout {
        &self.descriptor_set_layout
    }

    pub fn destroy(&self) {
        // DescriptorSet is owned by the pool.
        // Only the layout must be explicitly destroyed.
        self.descriptor_set_layout.destroy(self.vulkan(), self.context.device());
    }

}

impl ManagedDescriptorSet {

    pub fn link<R>(&self, binding: u32, linkable: &R)
    where
        R: DescriptorSetLinkable,
    {

        if let Some(binding) = self.descriptor_set_layout.bindings.get(binding as usize) {
            match linkable.descriptor_info() {
                DescriptorResourceInfo::Buffer(buffer_info) => {
                    let write_descriptor_set = VkWriteDescriptorSet {
                        dst_set: self.descriptor_set().handle(),
                        dst_binding: binding.binding,
                        descriptor_count: binding.descriptor_count,
                        descriptor_type: binding.descriptor_type,
                        p_buffer_info: &buffer_info,
                        ..Default::default()
                    };

                    self.context.vulkan().vk_vulkan_1_0.vk_update_descriptor_sets(&self.context.device().handle(), &[write_descriptor_set], &[], );
                }

                DescriptorResourceInfo::Image(image_info) => {
                    let write_descriptor_set = VkWriteDescriptorSet {
                        dst_set: self.descriptor_set().handle(),
                        dst_binding: binding.binding,
                        descriptor_count: binding.descriptor_count,
                        descriptor_type: binding.descriptor_type,
                        p_image_info: &image_info,
                        ..Default::default()
                    };

                    self.context.vulkan().vk_vulkan_1_0.vk_update_descriptor_sets(&self.context.device().vk_handle, &[write_descriptor_set], &[], );
                }
            }
        } else {
            panic!("Binding {} doesn't exist in this layout.", binding);
        }

    }

    pub fn link_image(&self, binding: u32, image_layout: VkImageLayout, image_view: &dyn ImageViewResourceTrait, sampler: &Sampler)
    {

        if let Some(binding) = self.descriptor_set_layout.bindings.get(binding as usize) {

            let image_info = VkDescriptorImageInfo {
                sampler: sampler.handle(),
                image_view: image_view.image_view().handle(),
                image_layout
            };

            let write_descriptor_set = VkWriteDescriptorSet {
                dst_set: self.descriptor_set().handle(),
                dst_binding: binding.binding,
                descriptor_count: binding.descriptor_count,
                descriptor_type: binding.descriptor_type,
                p_image_info: &image_info,
                ..Default::default()
            };

            self.context.vulkan().vk_vulkan_1_0.vk_update_descriptor_sets(&self.context.device().vk_handle, &[write_descriptor_set], &[], );

        } else {
            panic!("Binding {} doesn't exist in this layout.", binding);
        }

    }

    pub fn link_array<R>(&self, binding: u32, dst_array_element: u32, linkable: &R)
    where
        R: DescriptorSetLinkable,
    {

        if let Some(binding) = self.descriptor_set_layout.bindings.get(binding as usize) {
            match linkable.descriptor_info() {
                DescriptorResourceInfo::Buffer(buffer_info) => {
                    let write_descriptor_set = VkWriteDescriptorSet {
                        dst_set: self.descriptor_set().handle(),
                        dst_binding: binding.binding,
                        dst_array_element,
                        descriptor_count: 1,
                        descriptor_type: binding.descriptor_type,
                        p_buffer_info: &buffer_info,
                        ..Default::default()
                    };

                    self.context.vulkan().vk_vulkan_1_0.vk_update_descriptor_sets(&self.context.device().handle(), &[write_descriptor_set], &[], );
                }

                DescriptorResourceInfo::Image(image_info) => {
                    let write_descriptor_set = VkWriteDescriptorSet {
                        dst_set: self.descriptor_set().handle(),
                        dst_binding: binding.binding,
                        dst_array_element,
                        descriptor_count: 1,
                        descriptor_type: binding.descriptor_type,
                        p_image_info: &image_info,
                        ..Default::default()
                    };

                    self.context.vulkan().vk_vulkan_1_0.vk_update_descriptor_sets(&self.context.device().vk_handle, &[write_descriptor_set], &[], );
                }
            }
        } else {
            panic!("Binding {} doesn't exist in this layout.", binding);
        }

    }

}

impl ManagedDescriptorSet {

    fn create_layout(context: &VulkanContext, description: &ManagedDescriptorSetsDescription) -> Result<DescriptorSetLayout, VkError> {

        let bindings = description.bindings.iter().map(|binding| {
            VkDescriptorSetLayoutBinding {
                binding: binding.binding,
                descriptor_type: binding.descriptor_type,
                descriptor_count: binding.descriptor_count,
                stage_flags: binding.stage_flags,
                ..Default::default()
            }
        }).collect::<Vec<_>>();

        if description.enable_bindless {
            DescriptorSetLayout::bindless(context.vulkan(), context.device(), bindings.as_slice())
        } else {
            DescriptorSetLayout::new(context.vulkan(), context.device(), bindings.as_slice())
        }

    }

}

