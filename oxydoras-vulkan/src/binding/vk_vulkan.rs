use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::{vk_vulkan_1_0, vk_vulkan_1_1, vk_vulkan_1_2, vk_vulkan_1_3, vk_vulkan_1_4};

/// Point d'entrée du binding : les tables de fonctions de chaque version, et la bibliothèque dont elles
/// viennent.
///
/// Les tables ne contiennent que des adresses, valables tant que la bibliothèque est chargée. Elles sont
/// donc privées et accessibles uniquement par référence : le compilateur refuse qu'une table survive à
/// `VkVulkan`, donc à la bibliothèque.
#[derive(Debug)]
pub struct VkVulkan {
    vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkan,
    vk_vulkan_1_1: vk_vulkan_1_1::vk_vulkan::VkVulkan,
    vk_vulkan_1_2: vk_vulkan_1_2::vk_vulkan::VkVulkan,
    vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkan,
    vk_vulkan_1_4: vk_vulkan_1_4::vk_vulkan::VkVulkan,
    _library: VkLibrary,
}

impl VkVulkan {
    pub fn new(vk_library: VkLibrary) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_1: vk_vulkan_1_1::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_2: vk_vulkan_1_2::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_4: vk_vulkan_1_4::vk_vulkan::VkVulkan::new(&vk_library)?,
            _library: vk_library,
        })
    }

    pub fn v1_0(&self) -> &vk_vulkan_1_0::vk_vulkan::VkVulkan {
        &self.vk_vulkan_1_0
    }

    pub fn v1_1(&self) -> &vk_vulkan_1_1::vk_vulkan::VkVulkan {
        &self.vk_vulkan_1_1
    }

    pub fn v1_2(&self) -> &vk_vulkan_1_2::vk_vulkan::VkVulkan {
        &self.vk_vulkan_1_2
    }

    pub fn v1_3(&self) -> &vk_vulkan_1_3::vk_vulkan::VkVulkan {
        &self.vk_vulkan_1_3
    }

    pub fn v1_4(&self) -> &vk_vulkan_1_4::vk_vulkan::VkVulkan {
        &self.vk_vulkan_1_4
    }
}
