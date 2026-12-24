use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkPushConstantRange;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use crate::wrappers::{RawPipelineLayout, RawPipelineLayoutDescription};

#[derive(Debug, Default, Clone, Copy)]
pub struct PipelineLayoutDescription<'a> {
    /// `set_layouts[0]` décrit le set numéro 0 du shader, et ainsi de suite.
    pub set_layouts: &'a [&'a DescriptorSetLayout],
    pub push_constant_ranges: &'a [VkPushConstantRange],
}

/// Les ressources qu'attendent les shaders d'un pipeline. Plusieurs pipelines peuvent partager le même.
#[derive(Debug)]
pub struct PipelineLayout {
    raw_pipeline_layout: RawPipelineLayout,
}

impl PipelineLayout {
    pub fn new(device: &Device, description: &PipelineLayoutDescription) -> Result<Self, VkError> {
        let set_layouts: Vec<_> = description.set_layouts.iter().map(|set_layout| set_layout.raw_descriptor_set_layout()).collect();
        let raw_pipeline_layout = RawPipelineLayout::new(device.raw(), &RawPipelineLayoutDescription { set_layouts: &set_layouts, push_constant_ranges: description.push_constant_ranges })?;

        Ok(Self { raw_pipeline_layout })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_pipeline_layout.handle()
    }

    pub fn raw_pipeline_layout(&self) -> &RawPipelineLayout {
        &self.raw_pipeline_layout
    }
}
