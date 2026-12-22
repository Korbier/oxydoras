use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderModuleCreateFlags;
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkShaderModuleCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkShaderModuleCreateFlags,
    pub code_size: usize,
    pub p_code: *const u32,
}

impl Default for VkShaderModuleCreateInfo {
    fn default() -> Self {
        VkShaderModuleCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkShaderModuleCreateFlags::default(),
            code_size: 0,
            p_code: std::ptr::null(),
        }
    }
}
