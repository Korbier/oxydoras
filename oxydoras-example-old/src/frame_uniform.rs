use std::sync::Arc;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::ManagedDescriptorPool;
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::ManagedPipelineLayout;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::renderer_service::frame_in_flight_manager::FrameInFlightManager;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform::Uniform;

#[derive(Debug)]
pub struct FrameUniform<T: Uniform> {
    frames: FrameInFlightManager<T>,
}

impl<T: Uniform> FrameUniform<T> {

    pub fn new(vk: Arc<VulkanContext>, pool: &ManagedDescriptorPool) -> Result<Self, CoreError> {
        let frames = FrameInFlightManager::create(vk.swap_chain().swap_chain_image_count() as usize, |_| T::new(vk.clone(), pool))?;
        Ok(Self {
            frames
        })
    }

    pub fn layout(&self) -> &DescriptorSetLayout {
        self.frames.current().descriptor_set_layout()
    }

    pub fn update( &mut self, data: &T::CpuData) -> Result<(), CoreError> {
        self.frames.current_mut().update(data)
    }

    pub fn bind(&self, command_buffer: &ManagedCommandBuffer, pipeline_layout: &ManagedPipelineLayout, set_index: u32,) {
        command_buffer.bind_graphic_descriptor_sets( pipeline_layout.pipeline_layout().handle(), set_index, &[self.frames.current().descriptor_set().handle()],&[],);
    }

    pub fn next_frame(&mut self) {
        self.frames.next_frame();
    }

    pub fn destroy(&mut self) {
        for frame in &mut self.frames {
            frame.destroy();
        }
    }

}