pub mod descriptor_pool;
pub mod descriptor_set_layout;
pub mod descriptor_set_linkable;

use std::slice;
use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_descriptor_buffer_info::VkDescriptorBufferInfo;
use crate::binding::vk_vulkan_1_0::vk_descriptor_image_info::VkDescriptorImageInfo;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_write_descriptor_set::VkWriteDescriptorSet;
use crate::errors::vk_error::VkError;
use crate::toolkit::descriptor_set::descriptor_set_linkable::{DescriptorResource, DescriptorSetLinkable};
use crate::wrappers::{RawDescriptorSet, RawDescriptorSetLayout};

/// Les ressources que lit un shader : buffers et textures. Fourni par `DescriptorPool::allocate_descriptor_set`.
///
/// Il garde en vie son pool et son layout, mais pas les ressources liées : c'est à l'appelant de les garder tant que le GPU
/// se sert du set.
#[derive(Debug)]
pub struct DescriptorSet {
    raw_descriptor_set: RawDescriptorSet,

    /// Vulkan interdit de modifier un set dont le layout est détruit.
    raw_descriptor_set_layout: Arc<RawDescriptorSetLayout>,
}

impl DescriptorSet {
    fn new(raw_descriptor_set: RawDescriptorSet, raw_descriptor_set_layout: Arc<RawDescriptorSetLayout>) -> Self {
        Self { raw_descriptor_set, raw_descriptor_set_layout }
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_descriptor_set.handle()
    }

    pub fn raw(&self) -> &RawDescriptorSet {
        &self.raw_descriptor_set
    }

    /// Le layout avec lequel ce set a été alloué.
    pub fn raw_descriptor_set_layout(&self) -> &RawDescriptorSetLayout {
        &self.raw_descriptor_set_layout
    }
}

impl DescriptorSet {
    /// Donne une ressource au shader. `binding` est le numéro écrit dans le shader, pas la position dans le layout.
    ///
    /// Le GPU ne doit pas être en train de lire ce set, ou cet élément pour un layout `bindless`. Et sauf pour un layout `bindless`, un command buffer où il est déjà lié
    /// doit être enregistré de nouveau.
    pub fn link(&self, binding: u32, linkable: &impl DescriptorSetLinkable) -> Result<(), VkError> {
        self.link_array(binding, 0, linkable)
    }

    /// Comme `link`, pour un seul élément d'un binding qui est un tableau.
    pub fn link_array(&self, binding: u32, array_element: u32, linkable: &impl DescriptorSetLinkable) -> Result<(), VkError> {
        let layout_binding = self.raw_descriptor_set_layout.get_binding(binding).ok_or(VkError::DescriptorSetBindingNotFound { binding })?;

        let descriptor_count = layout_binding.count();
        if array_element >= descriptor_count {
            return Err(VkError::DescriptorSetElementOutOfBounds { binding, array_element, descriptor_count });
        }

        let descriptor_type = layout_binding.descriptor_type;
        let resource = linkable.descriptor_resource()?;
        if !resource.fits(descriptor_type) {
            return Err(VkError::DescriptorSetTypeMismatch { binding, descriptor_type });
        }

        let write = VkWriteDescriptorSet::default().dst_set(self.handle()).dst_binding(binding).dst_array_element(array_element).descriptor_type(descriptor_type);
        match resource {
            DescriptorResource::Buffer { buffer, offset, size } => {
                // Vulkan interdit aussi une partie vide.
                if size == 0 || !buffer.contains(offset, size) {
                    return Err(VkError::DescriptorSetInvalidBufferRange { binding, offset, size, buffer_size: buffer.size() });
                }
                let buffer_info = VkDescriptorBufferInfo { buffer: buffer.handle(), offset, range: size };
                self.update(write.buffer_infos(slice::from_ref(&buffer_info)));
            }
            DescriptorResource::Texture { image_view, sampler, image_layout } => {
                let image_info = VkDescriptorImageInfo { sampler: sampler.handle(), image_view: image_view.handle(), image_layout };
                self.update(write.image_infos(slice::from_ref(&image_info)));
            }
        }
        Ok(())
    }

    fn update(&self, write: VkWriteDescriptorSet) {
        let device = self.raw_descriptor_set.pool().device();
        // SAFETY: le set, son layout et la ressource existent encore, et `link_array` a vérifié le binding, l'élément, le type
        // et la partie du buffer.
        // Le reste revient à l'appelant : voir `DescriptorSet::link` et `toolkit`.
        unsafe { device.vulkan().v1_0().vk_update_descriptor_sets(&device.handle(), &[write], &[]) };
    }
}
