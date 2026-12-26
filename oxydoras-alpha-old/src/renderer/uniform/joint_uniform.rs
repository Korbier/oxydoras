use std::sync::Arc;
use glam::Mat4;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::frame::views::scene_view::SceneView;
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

const MIN_CAPACITY: usize = 64;

/// Matrices de joints de tous les modèles skinnés de la frame, dans un unique storage buffer.
///
/// Les matrices dépendent de la pose de chaque instance : le buffer est donc recalculé à chaque frame
/// (un par frame en vol), contrairement aux vertices/indices qui sont propres au `GpuMesh`.
/// Chaque skin de chaque modèle y occupe une plage contiguë ; `joint_offset` donne son début.
#[derive(Debug)]
pub struct JointUniform {
    context: Arc<VulkanContext>,
    buffer: Buffer,
    /// Nombre de matrices que `buffer` peut contenir.
    capacity: usize,
    descriptor_set: ManagedDescriptorSet,
    /// `offsets[indice dans SceneView::models][indice du skin]` = premier joint dans le buffer.
    offsets: Vec<Vec<u32>>,
}

impl JointUniform {

    pub fn create_descriptor_pool(context: Arc<VulkanContext>, size: u32) -> Result<ManagedDescriptorPool, CoreError> {
        ManagedDescriptorPool::new(
            context.clone(),
            &ManagedDescriptorPoolDescription::new(
                size,
                vec![
                    VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, descriptor_count: size },
                ])
        ).map_err(CoreError::VulkanError)
    }

    pub fn new(context: Arc<VulkanContext>, descriptor_pool: &ManagedDescriptorPool) -> Result<Self, CoreError> {

        let descriptor_set = ManagedDescriptorSet::new(context.clone(), descriptor_pool, &ManagedDescriptorSetsDescription {
            bindings: &[
                LayoutBinding::new(0, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
            ],
            ..Default::default()
        }).map_err(CoreError::VulkanError)?;

        // Le descripteur doit toujours pointer sur un buffer valide, même sans modèle skinné.
        let buffer = Self::create_buffer(&context, MIN_CAPACITY)?;
        descriptor_set.link(0, &buffer);

        Ok(Self {
            context,
            buffer,
            capacity: MIN_CAPACITY,
            descriptor_set,
            offsets: Vec::new(),
        })

    }

    /// Recalcule les matrices de joints de chaque modèle de la vue et les envoie au GPU.
    pub fn update(&mut self, scene_view: &SceneView, asset_service: &AssetService) -> Result<(), CoreError> {

        let mut matrices: Vec<Mat4> = Vec::new();
        self.offsets.clear();

        for model_object in &scene_view.models {

            let mut model_offsets = Vec::new();

            if let Some(model) = asset_service.cache.get_model(&model_object.model) {
                for skin_matrices in model.skin_joint_matrices(model_object.node_matrices.as_deref()) {
                    model_offsets.push(matrices.len() as u32);
                    matrices.extend(skin_matrices);
                }
            }

            self.offsets.push(model_offsets);

        }

        self.ensure_capacity(matrices.len())?;

        if !matrices.is_empty() {
            self.buffer.write(&matrices).map_err(CoreError::VulkanError)?;
        }

        Ok(())

    }

    /// Premier joint du skin `skin_index` du modèle `model_index` (indice dans `SceneView::models`).
    pub fn joint_offset(&self, model_index: usize, skin_index: usize) -> Option<u32> {
        self.offsets.get(model_index)?.get(skin_index).copied()
    }

    pub fn descriptor_set(&self) -> &DescriptorSet {
        self.descriptor_set.descriptor_set()
    }

    pub fn descriptor_set_layout(&self) -> &DescriptorSetLayout {
        self.descriptor_set.descriptor_set_layout()
    }

    pub fn destroy(&self) {
        self.buffer.destroy(&self.context.vulkan(), &self.context.device());
        self.descriptor_set.destroy();
    }

    fn create_buffer(context: &Arc<VulkanContext>, capacity: usize) -> Result<Buffer, CoreError> {
        let mut buffer = BufferUtils::storage(&context.vulkan(), &context.device(), (capacity * size_of::<Mat4>()) as u64).map_err(CoreError::VulkanError)?;
        buffer.allocate(&context.vulkan(), &context.physical_device(), &context.device()).map_err(CoreError::VulkanError)?;
        Ok(buffer)
    }

    /// Agrandit le buffer (en doublant) si nécessaire. Sûr ici : la fence de la frame a été attendue,
    /// le GPU n'utilise plus l'ancien buffer.
    fn ensure_capacity(&mut self, required: usize) -> Result<(), CoreError> {

        if required <= self.capacity {
            return Ok(());
        }

        let new_capacity = required.next_power_of_two();
        let new_buffer = Self::create_buffer(&self.context, new_capacity)?;
        self.descriptor_set.link(0, &new_buffer);

        let old_buffer = std::mem::replace(&mut self.buffer, new_buffer);
        old_buffer.destroy(&self.context.vulkan(), &self.context.device());
        self.capacity = new_capacity;

        Ok(())

    }

}
