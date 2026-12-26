use std::sync::Arc;
use glam::{Mat4, Vec4};
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform::Uniform;
use oxydoras_core::frame::views::scene_view::WorldData;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;
use oxydoras_vulkan::engine::buffer::buffer_utils::BufferUtils;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool, ManagedDescriptorPoolDescription};
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_set::{LayoutBinding, ManagedDescriptorSet, ManagedDescriptorSetsDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::wrappers::buffer::Buffer;
use oxydoras_vulkan::wrappers::descriptor_set::DescriptorSet;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;

#[derive(Debug)]
pub struct WorldUniform {
    context: Arc<VulkanContext>,
    buffer: Buffer,
    descriptor_set: ManagedDescriptorSet,
}

impl WorldUniform {

    pub fn create_descriptor_pool(context: Arc<VulkanContext>, size: u32) -> Result<ManagedDescriptorPool, CoreError> {
        ManagedDescriptorPool::new(
            context.clone(),
            &ManagedDescriptorPoolDescription::new(
                size, vec![
                    VkDescriptorPoolSize {
                        descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER,
                        descriptor_count: size
                    }
                ])
        ).map_err(CoreError::VulkanError)
    }

}

impl Uniform for WorldUniform {

    type CpuData = WorldData;

    fn new(context: Arc<VulkanContext>, descriptor_pool: &ManagedDescriptorPool) -> Result<Self, CoreError>
    where
        Self: Sized
    {

        let descriptor_set = ManagedDescriptorSet::new(
            context.clone(),
            &descriptor_pool,
            &ManagedDescriptorSetsDescription {
                bindings: &[
                    LayoutBinding::new(0,VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT | VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,)
                ],
                ..Default::default()
            }
        ).map_err(|err| CoreError::VulkanError(err))?;

        let mut buffer = BufferUtils::uniform(&context.vulkan(), &context.device(), size_of::<WorldUniformData>() as u64).map_err(|err| CoreError::VulkanError(err))?;
        buffer.allocate(&context.vulkan(), &context.physical_device(), &context.device()).map_err(|err| CoreError::VulkanError(err))?;

        descriptor_set.link(0, &buffer);

        Ok(Self {
            context,
            descriptor_set,
            buffer
        })

    }

    fn update(&mut self, data: &WorldData) -> Result<(), CoreError> {
        self.buffer.write(&[WorldUniformData::from(data)]).map_err(|err| CoreError::VulkanError(err))?;
        Ok(())
    }

    fn descriptor_set(&self) -> &DescriptorSet {
        self.descriptor_set.descriptor_set()
    }

    fn descriptor_set_layout(&self) -> &DescriptorSetLayout {
        self.descriptor_set.descriptor_set_layout()
    }

    fn destroy(&self) {
        self.buffer.destroy(&self.context.vulkan(), &self.context.device());
        self.descriptor_set.destroy();
    }

}

#[repr(C)]
#[derive(Clone, Copy)]
struct WorldUniformData {
    projection_perspective: Mat4,
    projection_orthographic: Mat4,
    view: Mat4,
    camera_position: Vec4,
}

impl From<&WorldData> for WorldUniformData {
    fn from(data: &WorldData) -> Self {
        Self {
            projection_perspective: data.projection_perspective,
            projection_orthographic: data.projection_orthographic,
            view: data.view,
            camera_position: data.camera_position.extend(1.0),
        }
    }
}