use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_pipeline_layout_create_info::VkPipelineLayoutCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::VkPushConstantRange;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::Device;

#[derive(Debug, Clone, Copy)]
pub struct PipelineLayoutDescription<'a> {
    pub set_layouts: &'a [VkNonDispatchableHandle],
    pub push_constant_ranges: &'a [VkPushConstantRange]
}

#[derive(Debug, Default)]
pub struct PipelineLayout {
    pub(crate) vk_handle: VkNonDispatchableHandle,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
///
/// destroy(...)
///     Releases the Vulkan resource.
impl PipelineLayout {

    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device, description: &PipelineLayoutDescription) -> Result<Self, VkError> {

        let mut pipeline_layout = PipelineLayout::default();

        let create_info = VkPipelineLayoutCreateInfo {
            set_layout_count: description.set_layouts.len() as _,
            p_set_layouts: description.set_layouts.as_ptr(),
            push_constant_range_count: description.push_constant_ranges.len() as _,
            p_push_constant_ranges: description.push_constant_ranges.as_ptr(),
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_pipeline_layout(&vk_device.vk_handle, &create_info, &mut pipeline_layout.vk_handle,);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(pipeline_layout)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

   pub fn destroy(&self, vk_vulkan: &VkVulkan, device: &Device) {
        vk_vulkan
            .vk_vulkan_1_0
            .vk_destroy_pipeline_layout(&device.vk_handle, self.vk_handle);
    }

}
