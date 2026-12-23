use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDescriptorSetLayoutCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_2::vk_descriptor_set_layout_binding_flags_create_info::VkDescriptorSetLayoutBindingFlagsCreateInfo;
use crate::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;
use std::sync::Arc;

#[derive(Debug, Default, Clone, Copy)]
pub struct RawDescriptorSetLayoutDescription<'a> {
    pub bindings: &'a [VkDescriptorSetLayoutBinding<'static>],

    /// Vide, ou un élément par binding, dans le même ordre. Sinon, `new` renvoie `VkError::DescriptorSetLayoutFlagsMismatch`.
    pub binding_flags: &'a [VkDescriptorBindingFlags],
}

#[derive(Debug)]
pub struct RawDescriptorSetLayout {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,

    pub(crate) bindings: Vec<VkDescriptorSetLayoutBinding<'static>>,
}

impl RawDescriptorSetLayout {
    pub fn new(device: &Arc<RawDevice>, description: &RawDescriptorSetLayoutDescription) -> Result<Self, VkError> {
        let RawDescriptorSetLayoutDescription { bindings, binding_flags } = *description;
        // Vulkan lirait au-delà de la slice la plus courte.
        if !binding_flags.is_empty() && binding_flags.len() != bindings.len() {
            return Err(VkError::DescriptorSetLayoutFlagsMismatch { binding_count: bindings.len(), flags_count: binding_flags.len() });
        }

        let mut binding_flags_create_info = VkDescriptorSetLayoutBindingFlagsCreateInfo::default().binding_flags(binding_flags);
        let mut create_info = VkDescriptorSetLayoutCreateInfo::default().bindings(bindings);

        if !binding_flags.is_empty() {
            create_info = create_info.push_next(&mut binding_flags_create_info);
        }

        // Vulkan l'exige dès qu'un binding peut changer après le bind.
        if binding_flags.iter().any(|flags| flags.contains(VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT)) {
            create_info = create_info.flags(VkDescriptorSetLayoutCreateFlags::VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT);
        }

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_descriptor_set_layout(&device.vk_handle, &create_info, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device), bindings: bindings.to_vec() })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawDescriptorSetLayout {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_descriptor_set_layout(&self.device.vk_handle, self.vk_handle) };
    }
}

impl RawDescriptorSetLayout {
    pub fn bindings(&self) -> &[VkDescriptorSetLayoutBinding<'static>] {
        &self.bindings
    }

    pub fn get_binding(&self, binding_number: u32) -> Option<&VkDescriptorSetLayoutBinding<'static>> {
        self.bindings.iter().find(|b| b.binding == binding_number)
    }
}
