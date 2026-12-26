use std::sync::Arc;
use bitflags::bitflags;
use glam::Vec4;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool, ManagedDescriptorPoolDescription};
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_set::{LayoutBinding, ManagedDescriptorSet, ManagedDescriptorSetsDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::buffer::buffer_utils::BufferUtils;
use oxydoras_vulkan::wrappers::buffer::Buffer;
use oxydoras_vulkan::wrappers::descriptor_set::DescriptorSet;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform::Uniform;
use oxydoras_core::frame::views::scene_view::{DirectionalLight, PointLight, SceneView, SpotLight};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;

#[derive(Debug)]
pub struct LightUniform {
    context: Arc<VulkanContext>,
    data_buffer: Buffer,
    directional_light_buffer: Option<Buffer>,
    directional_light_capacity: usize,
    point_light_buffer: Option<Buffer>,
    point_light_capacity: usize,
    spot_light_buffer: Option<Buffer>,
    spot_light_capacity: usize,
    descriptor_set: ManagedDescriptorSet,
}

impl Uniform for LightUniform {

    type CpuData = SceneView;

    fn new(context: Arc<VulkanContext>, descriptor_pool: &ManagedDescriptorPool) -> Result<Self, CoreError> {

        let descriptor_set = ManagedDescriptorSet::new(context.clone(), descriptor_pool, &ManagedDescriptorSetsDescription {
            bindings: &[
                LayoutBinding::new(0,VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER,VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,),
                LayoutBinding::new(1,VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,),
                LayoutBinding::new(2,VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,),
                LayoutBinding::new(3,VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,)
            ],
            ..Default::default()
        }).map_err(|err| CoreError::VulkanError(err))?;

        let mut data_buffer = BufferUtils::uniform(&context.vulkan(), &context.device(), size_of::<LightDataUniformData>() as u64).map_err(|err| CoreError::VulkanError(err))?;
        data_buffer.allocate(&context.vulkan(), &context.physical_device(), &context.device()).map_err(|err| CoreError::VulkanError(err))?;
        descriptor_set.link(0, &data_buffer);

        Ok(Self {
            context,
            descriptor_set,
            data_buffer,
            directional_light_buffer: None,
            directional_light_capacity: 0,
            point_light_buffer: None,
            point_light_capacity: 0,
            spot_light_buffer: None,
            spot_light_capacity: 0,
        })

    }

    fn update(&mut self, scene_view: &SceneView) -> Result<(), CoreError> {

        self.create_or_update_buffers(scene_view)?;

        let data = LightDataUniformData::from(scene_view);
        self.data_buffer.write(&[data]).map_err(|err| CoreError::VulkanError(err))?;

        let directional_lights = scene_view.directional_lights.iter().map(GpuDirectionalLight::from).collect::<Vec<_>>();
        if let Some(buffer) = self.directional_light_buffer.as_mut() {
            buffer.write(&directional_lights).map_err(CoreError::VulkanError)?;
        }
        let point_lights = scene_view.point_lights.iter().map(GpuPointLight::from).collect::<Vec<_>>();
        if let Some(buffer) = self.point_light_buffer.as_mut() {
            buffer.write(&point_lights).map_err(CoreError::VulkanError)?;
        }
        let spot_lights = scene_view.spot_lights.iter().map(GpuSpotLight::from).collect::<Vec<_>>();
        if let Some(buffer) = self.spot_light_buffer.as_mut() {
            buffer.write(&spot_lights).map_err(CoreError::VulkanError)?;
        }

        Ok(())

    }

    fn descriptor_set(&self,) -> &DescriptorSet {
        self.descriptor_set.descriptor_set()
    }

    fn descriptor_set_layout(&self,) -> &DescriptorSetLayout {
        self.descriptor_set.descriptor_set_layout()
    }

    fn destroy(&self) {
        if let Some(buffer) = &self.spot_light_buffer {
            buffer.destroy(&self.context.vulkan(), &self.context.device());
        }
        if let Some(buffer) = &self.point_light_buffer {
            buffer.destroy(&self.context.vulkan(), &self.context.device());
        }
        if let Some(buffer) = &self.directional_light_buffer {
            buffer.destroy(&self.context.vulkan(), &self.context.device());
        }
        self.data_buffer.destroy(&self.context.vulkan(), &self.context.device());
        self.descriptor_set.destroy();
    }

}

impl LightUniform {

    pub fn create_descriptor_pool(context: Arc<VulkanContext>, size: u32) -> Result<ManagedDescriptorPool, CoreError> {
        ManagedDescriptorPool::new(
            context.clone(),
            &ManagedDescriptorPoolDescription::new(
                size,
                vec![
                    VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, descriptor_count: size },
                    VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, descriptor_count: size * 3 },
                ])
        ).map_err(CoreError::VulkanError)
    }

    fn create_or_update_buffers(&mut self, scene_view: &SceneView) -> Result<(), CoreError> {

        let Self {
            context,
            descriptor_set,
            directional_light_buffer,
            directional_light_capacity,
            point_light_buffer,
            point_light_capacity,
            spot_light_buffer,
            spot_light_capacity,
            ..
        } = self;

        ensure_storage_buffer(context, descriptor_set, 1, directional_light_buffer, directional_light_capacity, scene_view.directional_lights.len(), size_of::<GpuDirectionalLight>())?;
        ensure_storage_buffer(context, descriptor_set, 2, point_light_buffer, point_light_capacity, scene_view.point_lights.len(), size_of::<GpuPointLight>())?;
        ensure_storage_buffer(context, descriptor_set, 3, spot_light_buffer, spot_light_capacity, scene_view.spot_lights.len(), size_of::<GpuSpotLight>())?;

        Ok(())

    }

}

fn ensure_storage_buffer(
    context: &Arc<VulkanContext>,
    descriptor_set: &ManagedDescriptorSet,
    binding: u32,
    buffer: &mut Option<Buffer>,
    capacity: &mut usize,
    required_count: usize,
    element_size: usize,
) -> Result<(), CoreError> {
    let required_capacity = required_count.max(1);
    if *capacity >= required_capacity {
        return Ok(());
    }

    let mut new_buffer = BufferUtils::storage(
        &context.vulkan(),
        &context.device(),
        (required_capacity * element_size) as u64,
    ).map_err(CoreError::VulkanError)?;
    new_buffer.allocate(&context.vulkan(), &context.physical_device(), &context.device())
        .map_err(CoreError::VulkanError)?;

    descriptor_set.link(binding, &new_buffer);
    if let Some(old_buffer) = buffer.replace(new_buffer) {
        old_buffer.destroy(&context.vulkan(), &context.device());
    }
    *capacity = required_capacity;
    Ok(())
}

bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct LightProperty: u32 {
        const VISIBLE = 1 << 0;
    }
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct GpuDirectionalLight {
    properties: u32,
    intensity: f32,
    _pad_0: f32,
    _pad_1: f32,
    color: [f32; 4],
    direction: [f32; 4],
}

impl From<&DirectionalLight> for GpuDirectionalLight {
    fn from(light: &DirectionalLight) -> Self {

        let mut dlight = Self {
            properties: 0,
            intensity: light.intensity,
            _pad_0: 0.0,
            _pad_1: 0.0,
            color: [light.color[0],light.color[1],light.color[2],1.0],
            direction: [light.direction.x,light.direction.y,light.direction.z,1.0],
        };

        if light.visible {
            dlight.properties |= LightProperty::VISIBLE.bits();
        }

        dlight

    }
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct GpuPointLight {
    properties: u32,
    intensity: f32,
    _pad_0: f32,
    _pad_1: f32,
    color: [f32; 4],
    attenuation: [f32; 4],
    position: [f32; 4],
}

impl From<&PointLight> for GpuPointLight {
    fn from(light: &PointLight) -> Self {

        let mut plight = Self {
            properties: 0,
            intensity: light.intensity,
            _pad_0: 0.0,
            _pad_1: 0.0,
            color: [light.color[0],light.color[1],light.color[2],1.0],
            attenuation: [light.attenuation.x,light.attenuation.y,light.attenuation.z,1.0],
            position: [light.position.x,light.position.y,light.position.z,1.0],
        };

        if light.visible {
            plight.properties |= LightProperty::VISIBLE.bits();
        }

        plight

    }
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct GpuSpotLight {
    properties: u32,
    intensity: f32,
    inner_cutoff: f32,
    outer_cutoff: f32,
    color: [f32; 4],
    attenuation: [f32; 4],
    position: [f32; 4],
    direction: [f32; 4],
}

impl From<&SpotLight> for GpuSpotLight {
    fn from(light: &SpotLight) -> Self {

        let mut slight = Self {
            properties: 0,
            intensity: light.intensity,
            inner_cutoff: light.cutoff.x,
            outer_cutoff: light.cutoff.y,
            color: [light.color[0],light.color[1],light.color[2],1.0],
            attenuation: [light.attenuation.x,light.attenuation.y,light.attenuation.z,1.0],
            position: [light.position.x,light.position.y,light.position.z,1.0],
            direction: [light.direction.x,light.direction.y,light.direction.z,1.0],
        };

        if light.visible {
            slight.properties |= LightProperty::VISIBLE.bits();
        }

        slight

    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
struct LightDataUniformData(Vec4);

impl From<&SceneView> for LightDataUniformData {
    fn from(view: &SceneView) -> Self {
        Self {
            0: Vec4::new(view.directional_lights.len() as _, view.point_lights.len() as _, view.spot_lights.len() as _, 1.0)
        }
    }
}
