use crate::binding::vk_device_fn::VkDeviceFn;
use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_3::vk_flags::VkPipelineStageFlags2;
use crate::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;

#[derive(Debug)]
pub struct VkVulkan {
    vk_cmd_begin_rendering: VkDeviceFn<VkCmdBeginRendering>,
    vk_cmd_end_rendering: VkDeviceFn<VkCmdEndRendering>,
    vk_cmd_write_timestamp_2: VkDeviceFn<VkCmdWriteTimestamp2>
}

impl VkVulkan {
    pub(crate) fn new(loader: &VkLoader) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_cmd_begin_rendering: unsafe { loader.get_device(c"vkCmdBeginRendering")? },
            vk_cmd_end_rendering: unsafe { loader.get_device(c"vkCmdEndRendering")? },
            vk_cmd_write_timestamp_2: unsafe { loader.get_device(c"vkCmdWriteTimestamp2")? }
        })
    }
}

type VkCmdBeginRendering = unsafe extern "system" fn(
    command_buffer: *const u8,
    p_rendering_info: *const VkRenderingInfo,
);

type VkCmdEndRendering = unsafe extern "system" fn(
    command_buffer: *const u8,
);

type VkCmdWriteTimestamp2 = unsafe extern "system" fn(
    command_buffer: *const u8,
    stage: VkPipelineStageFlags2,
    query_pool: VkNonDispatchableHandle,
    query: u32,
);

impl VkVulkan {

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBeginRendering.html>"]
    pub fn vk_cmd_begin_rendering(&self, command_buffer: &VkHandle, p_rendering_info: &VkRenderingInfo) {
        unsafe {
            (self.vk_cmd_begin_rendering)(command_buffer.raw_ptr(), p_rendering_info)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdEndRendering.html>"]
    pub fn vk_cmd_end_rendering(&self, command_buffer: &VkHandle) {
        unsafe {
            (self.vk_cmd_end_rendering)(command_buffer.raw_ptr())
        }
    }

    /// Demande la fonctionnalité `synchronization2`, voir `VkPhysicalDeviceSynchronization2Features`.
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdWriteTimestamp2.html>"]
    pub fn vk_cmd_write_timestamp_2(&self, command_buffer: &VkHandle, stage: VkPipelineStageFlags2, query_pool: VkNonDispatchableHandle, first_query: u32) {
        unsafe {
            (self.vk_cmd_write_timestamp_2)(command_buffer.raw_ptr(), stage, query_pool, first_query)
        }
    }

}