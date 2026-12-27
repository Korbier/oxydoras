use std::ffi::{CStr, c_char};
use crate::binding::constants::limits;
use crate::binding::vk_name::read_name;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct VkLayerProperties {
    pub layer_name: [c_char; limits::VK_MAX_EXTENSION_NAME_SIZE],
    pub spec_version: u32,
    pub implementation_version: u32,
    pub description: [c_char; limits::VK_MAX_DESCRIPTION_SIZE],
}

impl VkLayerProperties {
    /// Le nom de la layer. Vide si le zéro final manque.
    pub fn name(&self) -> &CStr {
        read_name(&self.layer_name)
    }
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
