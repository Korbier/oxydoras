use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_load_error::VkLoadError;

#[derive(Debug)]
pub struct VkVulkan {}

impl VkVulkan {
    pub(crate) fn new(_: &VkLoader) -> Result<Self, VkLoadError> {
        Ok(Self {})
    }
}
