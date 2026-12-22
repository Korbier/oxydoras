use std::ffi::c_char;
use crate::binding::constants::limits;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct ExtensionProperties {
    pub extension_name: [c_char; limits::VK_MAX_EXTENSION_NAME_SIZE],
    pub spec_version: u32,
}

impl Default for ExtensionProperties {
    fn default() -> Self {
        ExtensionProperties {
            extension_name: [0; limits::VK_MAX_EXTENSION_NAME_SIZE],
            spec_version: 0,
        }
    }
}
