use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_3::vk_flags::VkPipelineStageFlags2;
use crate::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;

#[derive(Debug)]
pub struct VkVulkan {}

#[derive(Debug)]
pub struct VkVulkanDevice {
    vk_cmd_begin_rendering: VkCmdBeginRendering,
    vk_cmd_end_rendering: VkCmdEndRendering,
    vk_cmd_write_timestamp: VkCmdWriteTimestamp2
}

impl VkVulkan {
    pub(crate) fn new(_: &VkLibrary) -> Result<Self, VkLoadError> {
        Ok(Self {})
    }
}

impl VkVulkanDevice {
    pub(crate) fn new(vulkan: &vk_vulkan_1_0::vk_vulkan::VkVulkan, device: &VkHandle) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_cmd_begin_rendering: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdBeginRendering")? },
            vk_cmd_end_rendering: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdEndRendering")? },
            vk_cmd_write_timestamp: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdWriteTimestamp")? }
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

impl VkVulkanDevice {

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

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdWriteTimestamp.html>"]
    pub fn vk_cmd_write_timestamp(&self, command_buffer: &VkHandle, stage: VkPipelineStageFlags2, query_pool: VkNonDispatchableHandle, first_query: u32) {
        unsafe {
            (self.vk_cmd_write_timestamp)(command_buffer.raw_ptr(), stage, query_pool, first_query)
        }
    }

}