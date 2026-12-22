use std::sync::Arc;
use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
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
    _library: Arc<VkLibrary>,
}

impl VkVulkan {
    pub fn new(vk_library: VkLibrary) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_1: vk_vulkan_1_1::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_2: vk_vulkan_1_2::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_4: vk_vulkan_1_4::vk_vulkan::VkVulkan::new(&vk_library)?,
            _library: Arc::new(vk_library),
        })
    }

    /// Charge les fonctions de `device`, à appeler une fois après `vk_create_device`.
    ///
    /// Le device doit être créé avec la version 1.3 au moins, sinon `vkCmdBeginRendering` est introuvable.
    pub fn load_device(&self, device: &VkHandle) -> Result<VkVulkanDevice, VkLoadError> {
        Ok(VkVulkanDevice {
            vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkanDevice::new(&self.vk_vulkan_1_0, device)?,
            vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkanDevice::new(&self.vk_vulkan_1_0, device)?,
            _library: Arc::clone(&self._library),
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

/// Les fonctions d'un device, obtenues par `VkVulkan::load_device`.
///
/// Elles mènent directement au pilote de ce device : ne les utiliser qu'avec lui, ses queues et ses command
/// buffers, et plus du tout après `vk_destroy_device`. La bibliothèque est partagée avec `VkVulkan`, elle
/// reste donc chargée tant que l'un des deux existe.
#[derive(Debug)]
pub struct VkVulkanDevice {
    vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkanDevice,
    vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkanDevice,
    _library: Arc<VkLibrary>,
}

impl VkVulkanDevice {
    pub fn v1_0(&self) -> &vk_vulkan_1_0::vk_vulkan::VkVulkanDevice {
        &self.vk_vulkan_1_0
    }

    pub fn v1_3(&self) -> &vk_vulkan_1_3::vk_vulkan::VkVulkanDevice {
        &self.vk_vulkan_1_3
    }
}
