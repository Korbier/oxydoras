use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDescriptorPoolCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;
use crate::errors::vk_error::VkError;
use crate::wrappers::{RawDescriptorSet, RawDescriptorSetLayout, RawDevice};

#[derive(Debug, Default, Clone, Copy)]
pub struct RawDescriptorPoolDescription<'a> {
    /// Le nombre de descriptor sets que le pool peut fournir.
    pub max_sets: u32,

    /// Le nombre de descriptors de chaque type, pour l'ensemble des sets.
    pub pool_sizes: &'a [VkDescriptorPoolSize],

    /// Nécessaire pour les layouts dont un binding peut changer après le bind, comme ceux du bindless.
    pub update_after_bind: bool,
}

#[derive(Debug)]
pub struct RawDescriptorPool {
    vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

impl RawDescriptorPool {
    pub fn new(device: &Arc<RawDevice>, description: &RawDescriptorPoolDescription) -> Result<Self, VkError> {
        let create_info = VkDescriptorPoolCreateInfo::default()
            .flags(if description.update_after_bind {
                VkDescriptorPoolCreateFlags::VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT
            } else {
                VkDescriptorPoolCreateFlags::default()
            })
            .max_sets(description.max_sets)
            .pool_sizes(description.pool_sizes);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        unsafe { device.vulkan().v1_0().vk_create_descriptor_pool(&device.handle(), &create_info, &mut vk_handle) }.into_result()?;

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl RawDescriptorPool {
    pub(crate) fn device(&self) -> &Arc<RawDevice> {
        &self.device
    }

    /// Un descriptor set encore vide, qui garde le pool en vie : d'où le `Arc`.
    pub fn allocate_descriptor_set(self: &Arc<Self>, layout: &RawDescriptorSetLayout) -> Result<RawDescriptorSet, VkError> {
        let set_layouts = [layout.handle()];
        let allocate_info = VkDescriptorSetAllocateInfo::default().descriptor_pool(self.vk_handle).set_layouts(&set_layouts);

        let mut vk_handles = [VkNonDispatchableHandle::default()];
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        unsafe { self.device.vulkan().v1_0().vk_allocate_descriptor_sets(&self.device.handle(), &allocate_info, &mut vk_handles) }.into_result()?;

        Ok(RawDescriptorSet::from_handle(self, vk_handles[0]))
    }

    /// Libère tous les descriptor sets du pool. `&mut` garantit qu'il n'en reste aucun, car chacun garde un `Arc` du pool. Le GPU ne
    /// doit plus s'en servir.
    pub fn reset(&mut self) -> Result<(), VkError> {
        // SAFETY: le device est valide, et aucun `RawDescriptorSet` ne peut survivre à cet appel. Le GPU revient à l'appelant : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_reset_descriptor_pool(&self.device.handle(), self.vk_handle) }.into_result()
    }
}

impl Drop for RawDescriptorPool {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_descriptor_pool(&self.device.handle(), self.vk_handle) };
    }
}
