use std::mem::size_of;
use std::sync::Arc;
use glam::Mat4;
use oxydoras_core::common::error::CoreError;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;
use oxydoras_vulkan::engine::buffer::buffer_utils::BufferUtils;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{
    ManagedDescriptorPool, ManagedDescriptorPoolDescription,
};
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_set::{
    LayoutBinding, ManagedDescriptorSet, ManagedDescriptorSetsDescription,
};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::wrappers::buffer::Buffer;
use oxydoras_vulkan::wrappers::descriptor_set::DescriptorSet;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;

const MIN_CAPACITY: usize = 64;

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct InstanceDrawData {
    pub model_matrix: Mat4,
    pub material_index: u32,
    pub joint_offset: u32,
    pub _padding: [u32; 2],
}

const _: () = assert!(size_of::<InstanceDrawData>() == 80);

pub struct DrawUniform {
    context: Arc<VulkanContext>,
    buffer: Buffer,
    capacity: usize,
    descriptor_set: ManagedDescriptorSet,
}

impl DrawUniform {
    pub fn create_descriptor_pool(
        context: Arc<VulkanContext>,
        size: u32,
    ) -> Result<ManagedDescriptorPool, CoreError> {
        ManagedDescriptorPool::new(
            context,
            &ManagedDescriptorPoolDescription::new(
                size,
                vec![VkDescriptorPoolSize {
                    descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,
                    descriptor_count: size,
                }],
            ),
        )
        .map_err(CoreError::VulkanError)
    }

    pub fn new(
        context: Arc<VulkanContext>,
        descriptor_pool: &ManagedDescriptorPool,
    ) -> Result<Self, CoreError> {
        let descriptor_set = ManagedDescriptorSet::new(
            context.clone(),
            descriptor_pool,
            &ManagedDescriptorSetsDescription {
                bindings: &[LayoutBinding::new(
                    0,
                    VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,
                    VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT,
                )],
                ..Default::default()
            },
        )
        .map_err(CoreError::VulkanError)?;

        let buffer = match Self::create_buffer(&context, MIN_CAPACITY) {
            Ok(buffer) => buffer,
            Err(error) => {
                descriptor_set.destroy();
                return Err(error);
            }
        };
        descriptor_set.link(0, &buffer);

        Ok(Self {
            context,
            buffer,
            capacity: MIN_CAPACITY,
            descriptor_set,
        })
    }

    pub fn update(&mut self, draws: &[InstanceDrawData]) -> Result<(), CoreError> {
        self.ensure_capacity(draws.len())?;
        if !draws.is_empty() {
            self.buffer.write(draws).map_err(CoreError::VulkanError)?;
        }
        Ok(())
    }

    pub fn descriptor_set(&self) -> &DescriptorSet {
        self.descriptor_set.descriptor_set()
    }

    pub fn descriptor_set_layout(&self) -> &DescriptorSetLayout {
        self.descriptor_set.descriptor_set_layout()
    }

    pub fn destroy(&self) {
        self.buffer
            .destroy(&self.context.vulkan(), &self.context.device());
        self.descriptor_set.destroy();
    }

    fn create_buffer(context: &Arc<VulkanContext>, capacity: usize) -> Result<Buffer, CoreError> {
        let mut buffer = BufferUtils::storage(
            &context.vulkan(),
            &context.device(),
            (capacity * size_of::<InstanceDrawData>()) as u64,
        )
        .map_err(CoreError::VulkanError)?;
        if let Err(error) =
            buffer.allocate(&context.vulkan(), &context.physical_device(), &context.device())
        {
            buffer.destroy(&context.vulkan(), &context.device());
            return Err(CoreError::VulkanError(error));
        }
        Ok(buffer)
    }

    fn ensure_capacity(&mut self, required: usize) -> Result<(), CoreError> {
        if required <= self.capacity {
            return Ok(());
        }

        let new_capacity = required
            .checked_next_power_of_two()
            .ok_or_else(|| CoreError::GenericError("Draw data capacity overflow".into()))?;
        let new_buffer = Self::create_buffer(&self.context, new_capacity)?;
        self.descriptor_set.link(0, &new_buffer);

        let old_buffer = std::mem::replace(&mut self.buffer, new_buffer);
        old_buffer.destroy(&self.context.vulkan(), &self.context.device());
        self.capacity = new_capacity;

        Ok(())
    }
}
