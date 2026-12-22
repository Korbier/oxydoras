use std::sync::Arc;
use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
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
    library: Arc<VkLibrary>,
}

impl VkVulkan {
    /// Toutes les fonctions, prises dans la bibliothèque. Utilisable avec n'importe quel device.
    pub fn new(vk_library: VkLibrary) -> Result<Self, VkLoadError> {
        let library = Arc::new(vk_library);
        Self::load(&VkLoader::new(&library), &library)
    }

    /// Les mêmes fonctions, mais celles de device mènent directement au pilote de `device`.
    ///
    /// À appeler une fois après `vk_create_device`, puis à utiliser partout à la place de `self`, avec ce
    /// device seulement. Le device doit être en version 1.3 au moins, sinon `vkCmdBeginRendering` est
    /// introuvable.
    pub fn for_device(&self, device: &VkHandle) -> Result<Self, VkLoadError> {
        Self::load(&VkLoader::for_device(&self.library, device)?, &self.library)
    }

    fn load(loader: &VkLoader, library: &Arc<VkLibrary>) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkan::new(loader)?,
            vk_vulkan_1_1: vk_vulkan_1_1::vk_vulkan::VkVulkan::new(loader)?,
            vk_vulkan_1_2: vk_vulkan_1_2::vk_vulkan::VkVulkan::new(loader)?,
            vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkan::new(loader)?,
            vk_vulkan_1_4: vk_vulkan_1_4::vk_vulkan::VkVulkan::new(loader)?,
            library: Arc::clone(library),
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
