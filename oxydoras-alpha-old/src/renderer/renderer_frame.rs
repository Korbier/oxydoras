use std::sync::Arc;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::common::resources::Resources;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform::Uniform;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::sync::managed_fence::ManagedFence;
use oxydoras_vulkan::engine::sync::managed_semaphore::{ManagedSemaphore, ManagedSemaphoreDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use crate::renderer::indirect_drawing::indirect_commands::IndirectCommands;
use crate::renderer::uniform::joint_uniform::JointUniform;
use crate::renderer::uniform::draw_uniform::DrawUniform;
use crate::renderer::uniform::light_uniform::LightUniform;
use crate::renderer::uniform::world_uniform::WorldUniform;

pub(crate) struct RendererFrame {
    pub(crate) command_buffer: ManagedCommandBuffer,
    pub(crate) fence: ManagedFence,
    pub(crate) semaphore_acquired: ManagedSemaphore,
    pub(crate) resources: Resources,
}

impl RendererFrame {

    pub fn new(
        vulkan_context: Arc<VulkanContext>,
        command_buffer: ManagedCommandBuffer,
        world_data_uniform: WorldUniform,
        light_uniform: LightUniform,
        joint_uniform: JointUniform,
        draw_uniform: DrawUniform
    ) -> Result<Self, CoreError> {

        let mut resources = Resources::default();
        resources.insert(world_data_uniform);
        resources.insert(light_uniform);
        resources.insert(joint_uniform);
        resources.insert(draw_uniform);
        resources.insert(IndirectCommands::new(vulkan_context.clone(), 1)?);

        Ok(Self{
            command_buffer,
            fence: ManagedFence::signaled(vulkan_context.clone()).map_err(|err| CoreError::VulkanError(err))?,
            semaphore_acquired: ManagedSemaphore::new(vulkan_context.clone(), &ManagedSemaphoreDescription {}).map_err(|err| CoreError::VulkanError(err))?,
            resources
        })

    }

    pub fn get_world_data_layout(&self) -> &DescriptorSetLayout {
        self.resources.get::<WorldUniform>().expect("WorldUniform manquant dans les ressources de la frame").descriptor_set_layout()
    }

    pub fn get_light_data_layout(&self) -> &DescriptorSetLayout {
        self.resources.get::<LightUniform>().expect("LightUniform manquant dans les ressources de la frame").descriptor_set_layout()
    }

    pub fn get_joint_data_layout(&self) -> &DescriptorSetLayout {
        self.resources.get::<JointUniform>().expect("JointUniform manquant dans les ressources de la frame").descriptor_set_layout()
    }

    pub fn get_draw_data_layout(&self) -> &DescriptorSetLayout {
        self.resources.get::<DrawUniform>().expect("DrawUniform manquant dans les ressources de la frame").descriptor_set_layout()
    }

    pub fn get_world_data_mut(&mut self) -> Option<&mut WorldUniform> {
        self.resources.get_mut::<WorldUniform>()
    }

    pub fn get_light_data_mut(&mut self) -> Option<&mut LightUniform> {
        self.resources.get_mut::<LightUniform>()
    }

    pub fn get_joint_data_mut(&mut self) -> Option<&mut JointUniform> {
        self.resources.get_mut::<JointUniform>()
    }

    pub fn destroy(&mut self) {
        self.fence.destroy();
        self.semaphore_acquired.destroy();
        self.resources.get_mut::<IndirectCommands>().expect("IndirectBuffer manquant dans les ressources de la frame").destroy();
        self.resources.get_mut::<WorldUniform>().expect("WorldUniform manquant dans les ressources de la frame").destroy();
        self.resources.get_mut::<LightUniform>().expect("LightUniform manquant dans les ressources de la frame").destroy();
        self.resources.get_mut::<JointUniform>().expect("JointUniform manquant dans les ressources de la frame").destroy();
        self.resources.get_mut::<DrawUniform>().expect("DrawUniform manquant dans les ressources de la frame").destroy();
    }

}
