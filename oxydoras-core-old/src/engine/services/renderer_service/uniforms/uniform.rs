use std::sync::Arc;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::wrappers::descriptor_set::DescriptorSet;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use crate::common::error::CoreError;

pub trait Uniform {

    type CpuData;

    fn new(context: Arc<VulkanContext>, pool: &ManagedDescriptorPool) -> Result<Self, CoreError>
    where
        Self: Sized;

    fn update(&mut self, data: &Self::CpuData) -> Result<(), CoreError>;

    fn descriptor_set(&self) -> &DescriptorSet;

    fn descriptor_set_layout(&self) -> &DescriptorSetLayout;

    fn destroy(&self);

}