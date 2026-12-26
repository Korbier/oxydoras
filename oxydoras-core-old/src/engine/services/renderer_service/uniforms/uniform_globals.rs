use std::sync::Arc;
use glam::{Mat4, Vec4};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::ManagedDescriptorPool;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_set::{LayoutBinding, ManagedDescriptorSet, ManagedDescriptorSetsDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::buffer::buffer_utils::BufferUtils;
use oxydoras_vulkan::wrappers::buffer::Buffer;
use oxydoras_vulkan::wrappers::descriptor_set::DescriptorSet;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use crate::common::error::CoreError;
use crate::engine::services::renderer_service::uniforms::uniform::Uniform;
use crate::frame::views::scene_view::WorldData;

#[derive(Debug)]
pub struct UniformGlobals {
    context: Arc<VulkanContext>,
    buffer: Buffer,
    descriptor_set: ManagedDescriptorSet,
}

impl Uniform for UniformGlobals {

    type CpuData = WorldData;

    fn new(context: Arc<VulkanContext>, descriptor_pool: &ManagedDescriptorPool) -> Result<Self, CoreError> {

        let descriptor_set = ManagedDescriptorSet::new(context.clone(), descriptor_pool, &ManagedDescriptorSetsDescription {
            bindings: &[
                LayoutBinding::new(0,VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER,VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT,)
            ],
            ..Default::default()
        }).map_err(|err| CoreError::VulkanError(err))?;

        let mut buffer = BufferUtils::uniform(&context.vulkan(), &context.device(), size_of::<GlobalsUniformData>() as u64).map_err(|err| CoreError::VulkanError(err))?;
        buffer.allocate(&context.vulkan(), &context.physical_device(), &context.device()).map_err(|err| CoreError::VulkanError(err))?;

        descriptor_set.link(0, &buffer);

        Ok(Self {
            context,
            descriptor_set,
            buffer
        })

    }

    fn update(&mut self, globals: &WorldData) -> Result<(), CoreError> {
        let data = GlobalsUniformData::from(globals);
        self.buffer.write(&[data]).map_err(|err| CoreError::VulkanError(err))?;
        Ok(())
    }

    fn descriptor_set(&self,) -> &DescriptorSet {
        self.descriptor_set.descriptor_set()
    }

    fn descriptor_set_layout(&self,) -> &DescriptorSetLayout {
        self.descriptor_set.descriptor_set_layout()
    }

    fn destroy(&self) {
        self.buffer.destroy(&self.context.vulkan(), &self.context.device());
        self.descriptor_set.destroy();
    }

}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct GlobalsUniformData {
    pub projection_perspective: Mat4,
    pub projection_orthographic: Mat4,
    pub view: Mat4,
    pub camera_position: Vec4,
}

impl From<&WorldData> for GlobalsUniformData {

    fn from(globals: &WorldData) -> Self {
        Self {
            projection_perspective: globals.projection_perspective,
            projection_orthographic: globals.projection_orthographic,
            view: globals.view,
            camera_position: globals.camera_position.extend(1.0),
        }
    }

}
