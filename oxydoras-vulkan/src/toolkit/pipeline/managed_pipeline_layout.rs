use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkPushConstantRange;
use crate::engine::vulkan_context::VulkanContext;
use crate::errors::vk_error::VkError;
use crate::wrappers::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};

#[derive(Default)]
pub struct ManagedPipelineLayoutDescription<'a> {
    pub set_layouts: &'a [VkNonDispatchableHandle],
    pub push_constant_ranges: &'a [VkPushConstantRange]
}

#[derive(Debug)]
pub struct ManagedPipelineLayout {
    context: Arc<VulkanContext>,
    pipeline_layout: PipelineLayout,
}

impl ManagedPipelineLayout {

   pub fn new(context: Arc<VulkanContext>, description: &ManagedPipelineLayoutDescription) -> Result<Self, VkError> {

        let pipeline_layout = PipelineLayout::new(&context.vulkan(), &context.device(), &PipelineLayoutDescription{
            set_layouts: description.set_layouts,
            push_constant_ranges: description.push_constant_ranges
        })?;

        Ok(Self {
            context: context.clone(),
            pipeline_layout
        })

    }

    pub fn pipeline_layout(&self) -> &PipelineLayout {
        &self.pipeline_layout
    }

    pub fn destroy(&self) {
        self.pipeline_layout.destroy(&self.context.vulkan(), &self.context.device());
    }

}
