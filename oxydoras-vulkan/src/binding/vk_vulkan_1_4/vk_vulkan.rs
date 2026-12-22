use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;

#[derive(Debug)]
pub struct VkVulkan {}

impl VkVulkan {
    pub(crate) fn new(_: &VkLibrary) -> Result<Self, VkLoadError> {
        Ok(Self {})
    }
}
