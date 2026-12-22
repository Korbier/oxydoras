use crate::binding::vk_library::VkLibrary;

#[derive(Debug)]
pub struct VkVulkan {}

impl VkVulkan {
    pub fn new(_: &VkLibrary) -> VkVulkan {
        VkVulkan {}
    }
}
