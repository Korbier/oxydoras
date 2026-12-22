use crate::binding::vk_library::{VkLibrary, VkLoadError};

#[derive(Debug)]
pub struct VkVulkan {}

impl VkVulkan {
    pub fn new(_: &VkLibrary) -> Result<Self, VkLoadError> {
        Ok(Self {})
    }
}
