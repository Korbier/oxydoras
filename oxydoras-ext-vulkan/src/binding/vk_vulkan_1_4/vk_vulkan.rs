use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_load_error::VkLoadError;

#[derive(Debug)]
pub struct VkVulkan14 {}

impl VkVulkan14 {
    pub(crate) fn new(_: &VkLoader) -> Result<Self, VkLoadError> {
        Ok(Self {})
    }
}
