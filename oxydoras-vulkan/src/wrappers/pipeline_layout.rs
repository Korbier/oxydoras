use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_pipeline_layout_create_info::VkPipelineLayoutCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::VkPushConstantRange;
use crate::errors::vk_error::VkError;
use crate::wrappers::descriptor_set_layout::RawDescriptorSetLayout;
use crate::wrappers::device::RawDevice;

#[derive(Debug, Clone, Copy)]
pub struct RawPipelineLayoutDescription<'a> {
    pub set_layouts: &'a [&'a RawDescriptorSetLayout],
    pub push_constant_ranges: &'a [VkPushConstantRange],
}

#[derive(Debug)]
pub struct RawPipelineLayout {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawPipelineLayout {
    pub fn new(device: &Arc<RawDevice>, description: &RawPipelineLayoutDescription) -> Result<Self, VkError> {
        let set_layouts: Vec<_> = description.set_layouts.iter().map(|layout| layout.handle()).collect();
        let create_info = VkPipelineLayoutCreateInfo::default().set_layouts(&set_layouts).push_constant_ranges(description.push_constant_ranges);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_pipeline_layout(&device.vk_handle, &create_info, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawPipelineLayout {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_pipeline_layout(&self.device.vk_handle, self.vk_handle) };
    }
}
