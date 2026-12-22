use std::ffi::c_char;
use crate::binding::constants::limits;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct VkLayerProperties {
    pub layer_name: [c_char; limits::VK_MAX_EXTENSION_NAME_SIZE],
    pub spec_version: u32,
    pub implementation_version: u32,
    pub description: [c_char; limits::VK_MAX_DESCRIPTION_SIZE],
}

impl Default for VkLayerProperties {
    fn default() -> Self {
        VkLayerProperties {
            layer_name: [0; limits::VK_MAX_EXTENSION_NAME_SIZE],
            spec_version: 0,
            implementation_version: 0,
            description: [0; limits::VK_MAX_DESCRIPTION_SIZE],
        }
    }
}
