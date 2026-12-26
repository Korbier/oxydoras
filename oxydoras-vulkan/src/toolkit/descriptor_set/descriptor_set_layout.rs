use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::{RawDescriptorSetLayout, RawDescriptorSetLayoutDescription};

/// Ce qu'un shader attend dans un descriptor set. Un seul suffit pour tous les sets de même forme.
#[derive(Debug)]
pub struct DescriptorSetLayout {
    /// Partagé avec les descriptor sets, qui en ont besoin tant qu'on les modifie.
    raw_descriptor_set_layout: Arc<RawDescriptorSetLayout>,
}

impl DescriptorSetLayout {
    pub fn new(device: &Device, bindings: &[VkDescriptorSetLayoutBinding<'static>]) -> Result<Self, VkError> {
        let raw_descriptor_set_layout = RawDescriptorSetLayout::new(device.raw(), &RawDescriptorSetLayoutDescription { bindings, ..Default::default() })?;

        Ok(Self { raw_descriptor_set_layout: Arc::new(raw_descriptor_set_layout) })
    }

    /// Tous les descriptors peuvent rester vides tant que le shader ne les lit pas. Les textures, les samplers et les
    /// storage buffers peuvent aussi changer après le bind, et même pendant que le GPU dessine s'il ne lit pas l'élément changé ; les
    /// autres types, comme les uniform buffers, non.
    ///
    /// Vulkan interdit les types `..._DYNAMIC` à côté d'un binding qui peut changer après le bind : les mettre dans un autre
    /// layout, créé avec `new`.
    ///
    /// Le device doit avoir été créé avec `use_bindless_descriptor`, et le pool avec `update_after_bind`.
    pub fn bindless(device: &Device, bindings: &[VkDescriptorSetLayoutBinding<'static>]) -> Result<Self, VkError> {
        let binding_flags: Vec<_> = bindings.iter().map(|binding| DescriptorSetLayout::bindless_flags(binding.descriptor_type)).collect();
        let raw_descriptor_set_layout = RawDescriptorSetLayout::new(device.raw(), &RawDescriptorSetLayoutDescription { bindings, binding_flags: &binding_flags })?;

        Ok(Self { raw_descriptor_set_layout: Arc::new(raw_descriptor_set_layout) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_descriptor_set_layout.handle()
    }

    pub fn raw(&self) -> &RawDescriptorSetLayout {
        &self.raw_descriptor_set_layout
    }

    pub(super) fn shared(&self) -> Arc<RawDescriptorSetLayout> {
        Arc::clone(&self.raw_descriptor_set_layout)
    }

    pub fn bindings(&self) -> &[VkDescriptorSetLayoutBinding<'static>] {
        self.raw_descriptor_set_layout.bindings()
    }
}

impl DescriptorSetLayout {
    /// Changer un descriptor après le bind demande une option du GPU par type. `Device` n'active que celles-ci, avec
    /// `use_bindless_descriptor`.
    fn bindless_flags(descriptor_type: VkDescriptorType) -> VkDescriptorBindingFlags {
        match descriptor_type {
            VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER | VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER | VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE | VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER => {
                VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT | VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT | VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT
            }
            _ => VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT,
        }
    }
}
