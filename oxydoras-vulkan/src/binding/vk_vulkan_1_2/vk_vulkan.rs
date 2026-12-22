use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_load_error::VkLoadError;

#[derive(Debug)]
pub struct VkVulkan12 {}

impl VkVulkan12 {
    pub(crate) fn new(_: &VkLoader) -> Result<Self, VkLoadError> {
        Ok(Self {})
    }
}
