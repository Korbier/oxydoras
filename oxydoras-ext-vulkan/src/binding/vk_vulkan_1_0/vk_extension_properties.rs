use std::ffi::{CStr, c_char};
use crate::binding::constants::limits;
use crate::binding::vk_name::read_name;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct VkExtensionProperties {
    pub extension_name: [c_char; limits::VK_MAX_EXTENSION_NAME_SIZE],
    pub spec_version: u32,
}

impl VkExtensionProperties {
    /// Le nom de l'extension. Vide si le zéro final manque.
    pub fn name(&self) -> &CStr {
        read_name(&self.extension_name)
    }
}

impl Default for VkExtensionProperties {
    fn default() -> Self {
        VkExtensionProperties { extension_name: [0; limits::VK_MAX_EXTENSION_NAME_SIZE], spec_version: 0 }
    }
}
