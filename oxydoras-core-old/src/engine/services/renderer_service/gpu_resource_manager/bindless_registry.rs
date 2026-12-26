use std::fmt::Display;
use std::sync::Arc;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkMemoryPropertyFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool, ManagedDescriptorPoolDescription};
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_set::{LayoutBinding, ManagedDescriptorSet, ManagedDescriptorSetsDescription};
use oxydoras_vulkan::engine::image::gpu_texture::GpuTexture;
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::ManagedPipelineLayout;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::wrappers::buffer::{Buffer, BufferDescription};
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use crate::common::error::CoreError;
use crate::engine::services::renderer_service::gpu_resource_manager::bindless_index_allocator::BindlessIndexAllocator;
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource::{GpuMaterial};

pub const MAX_TEXTURES: u32 = 1024;
pub const MAX_MATERIALS: u32 = 1000;

#[derive(Copy, Clone, Debug)]
pub struct BindlessHandle {
    pub index: u32,
}

impl BindlessHandle {
    pub fn new(index: u32) -> Self {
        Self { index }
    }
}

impl Display for BindlessHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.index)
    }
}

#[derive(Debug)]
pub struct BindlessResource<T> {
    pub handle: BindlessHandle,
    pub resource: T,
}

impl<T> BindlessResource<T> {
    pub fn new(handle: u32, resource: T) -> Self {
        Self {
            handle: BindlessHandle::new(handle),
            resource,
        }
    }
}

#[derive(Debug)]
pub struct BindlessRegistry {
    context: Arc<VulkanContext>,
    pub index_allocator: BindlessIndexAllocator,
    pub descriptor_pool: ManagedDescriptorPool,
    pub descriptor_set: ManagedDescriptorSet,
    pub material_storage_buffer: Buffer,
}

impl BindlessRegistry {

    pub fn new(vulkan_context: Arc<VulkanContext>) -> Result<Self, CoreError> {

        let descriptor_pool = ManagedDescriptorPool::new(
            vulkan_context.clone(),
            &ManagedDescriptorPoolDescription::new(
                1,
                vec![
                    VkDescriptorPoolSize {
                        descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,
                        descriptor_count: 1,
                    },
                    VkDescriptorPoolSize {
                        descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
                        descriptor_count: MAX_TEXTURES,
                    }
                ]
            )
            .enable_update_after_bind()
        ).map_err(|vk_err| CoreError::VulkanError(vk_err))?;

        let descriptor_set = ManagedDescriptorSet::new(
            vulkan_context.clone(),
            &descriptor_pool,
            &ManagedDescriptorSetsDescription {
                bindings: &[
                    LayoutBinding::new(0, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT | VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT,),
                    LayoutBinding::new(1, VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,).with_descriptor_count(MAX_TEXTURES)
                ],
                enable_bindless: true
            }
        ).map_err(|vk_err| CoreError::VulkanError(vk_err))?;

        let mut material_storage_buffer = Buffer::new(
            vulkan_context.vulkan(),
            vulkan_context.device(),
            &BufferDescription::new(
                (MAX_MATERIALS as usize *size_of::<GpuMaterial>()) as u64,
                VkBufferUsageFlags::VK_BUFFER_USAGE_STORAGE_BUFFER_BIT,
                VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
            )
        ).map_err(|vk_err| CoreError::VulkanError(vk_err))?;
        material_storage_buffer.allocate(vulkan_context.vulkan(), vulkan_context.physical_device(), vulkan_context.device()).map_err(|vk_err| CoreError::VulkanError(vk_err))?;

        descriptor_set.link(0, &material_storage_buffer);

        Ok(Self {
            context: vulkan_context.clone(),
            index_allocator: BindlessIndexAllocator::new(),
            descriptor_pool,
            descriptor_set,
            material_storage_buffer
        })

    }

    pub fn destroy(&self) {
        self.descriptor_set.destroy();
        self.descriptor_pool.destroy();
        self.material_storage_buffer.destroy(self.context.vulkan(), self.context.device());
    }

}

impl BindlessRegistry {

    pub fn register_texture(&mut self, texture: GpuTexture) -> BindlessResource<GpuTexture> {
        let index = self.index_allocator.allocate_texture_index();
        //self.descriptor_set.link_at(1, index, &texture);
        BindlessResource::new(index, texture)
    }

    pub fn activate_texture(&mut self, texture: &BindlessResource<GpuTexture>) {
        self.descriptor_set.link_array(1, texture.handle.index, &texture.resource);
    }

    pub fn register_material(&mut self, gpu_material: GpuMaterial) -> BindlessResource<GpuMaterial> {

        let index = self.index_allocator.allocate_material_index();
        let offset = (index as usize * size_of::<GpuMaterial>()) as u32;

        self.material_storage_buffer.write_at(offset, &[gpu_material]).expect("Failed to write material to storage buffer");

        BindlessResource::new(index, gpu_material)

    }

    pub fn release_texture_index(&mut self, index: u32) {
        self.index_allocator.release_texture_index(index);
    }

    pub fn release_material_index(&mut self, index: u32) {
        self.index_allocator.release_material_index(index);
    }

}

impl BindlessRegistry {

    pub fn bind(&self, command_buffer: &ManagedCommandBuffer, pipeline_layout: &ManagedPipelineLayout, set_index: u32,) {
        command_buffer.bind_graphic_descriptor_sets( pipeline_layout.pipeline_layout().handle(), set_index, &[self.descriptor_set.descriptor_set().handle()],&[],);
    }

    pub fn layout(&self) -> &DescriptorSetLayout {
        self.descriptor_set.descriptor_set_layout()
    }

}


