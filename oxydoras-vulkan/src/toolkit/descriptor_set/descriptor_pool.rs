use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use crate::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::toolkit::descriptor_set::DescriptorSet;
use crate::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use crate::wrappers::{RawDescriptorPool, RawDescriptorPoolDescription};

#[derive(Debug, Clone, Copy)]
pub struct DescriptorPoolDescription<'a> {
    /// Le nombre de descriptor sets que le pool peut fournir.
    pub max_sets: u32,

    /// Le nombre de descriptors de chaque type, pour l'ensemble des sets.
    pub pool_sizes: &'a [VkDescriptorPoolSize],

    /// Nécessaire pour les layouts créés avec `DescriptorSetLayout::bindless`.
    pub update_after_bind: bool,
}

/// De quoi commencer : 4096 sets, 1024 uniform buffers, 1024 storage buffers et 4096 textures.
impl Default for DescriptorPoolDescription<'_> {
    fn default() -> Self {
        Self {
            max_sets: 4096,
            pool_sizes: &[
                VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, descriptor_count: 1024 },
                VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, descriptor_count: 1024 },
                VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, descriptor_count: 4096 },
            ],
            update_after_bind: false,
        }
    }
}

/// Fournit des descriptor sets. Chacun garde le pool en vie : le détruire en premier ne pose pas de problème.
#[derive(Debug)]
pub struct DescriptorPool {
    raw_descriptor_pool: Arc<RawDescriptorPool>,
}

impl DescriptorPool {
    pub fn new(device: &Device, description: &DescriptorPoolDescription) -> Result<Self, VkError> {
        let DescriptorPoolDescription { max_sets, pool_sizes, update_after_bind } = *description;
        let raw_descriptor_pool = RawDescriptorPool::new(device.raw(), &RawDescriptorPoolDescription { max_sets, pool_sizes, update_after_bind })?;
        Ok(Self { raw_descriptor_pool: Arc::new(raw_descriptor_pool) })
    }

    pub fn raw_descriptor_pool(&self) -> &Arc<RawDescriptorPool> {
        &self.raw_descriptor_pool
    }

    /// Un descriptor set encore vide : lier ses ressources avec `DescriptorSet::link` avant de s'en servir. Plusieurs sets
    /// peuvent partager le même layout.
    ///
    /// La place prise n'est rendue que par `reset`, ou par la destruction du pool : abandonner le set ne suffit pas.
    pub fn allocate_descriptor_set(&self, layout: &DescriptorSetLayout) -> Result<DescriptorSet, VkError> {
        let raw_descriptor_set = self.raw_descriptor_pool.allocate_descriptor_set(layout.raw_descriptor_set_layout())?;
        Ok(DescriptorSet::new(raw_descriptor_set, layout.shared()))
    }

    /// Reprend la place de tous les sets d'un coup, bien plus vite qu'un par un. Le cas d'un pool par frame. Le GPU doit avoir fini
    /// de s'en servir.
    ///
    /// Renvoie `VkError::DescriptorPoolStillInUse` s'il reste un `DescriptorSet` de ce pool : son handle ne vaudrait plus rien.
    pub fn reset(&mut self) -> Result<(), VkError> {
        Arc::get_mut(&mut self.raw_descriptor_pool).ok_or(VkError::DescriptorPoolStillInUse)?.reset()
    }
}
