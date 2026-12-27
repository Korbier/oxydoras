use std::ffi::CStr;
use std::sync::Arc;
use crate::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME, KHR_WIN32_SURFACE_NAME};
use crate::binding::vk_extension::{vk_debug_utils, vk_khr_surface, vk_khr_swapchain};
use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::{vk_vulkan_1_0, vk_vulkan_1_1, vk_vulkan_1_2, vk_vulkan_1_3, vk_vulkan_1_4};

/// Point d'entrée du binding : les tables de fonctions de chaque version et de chaque extension, et la
/// bibliothèque dont elles viennent.
///
/// Les tables ne contiennent que des adresses, valables tant que la bibliothèque est chargée. Elles sont
/// donc privées et accessibles uniquement par référence : le compilateur refuse qu'une table survive à
/// `VkVulkan`, donc à la bibliothèque.
///
/// Les fonctions d'extension n'existent qu'une fois l'extension activée. D'où trois étapes :
///
/// ```no_run
/// # use oxydoras_ext_vulkan::binding::{vk_library::VkLibrary, vk_load_error::VkLoadError, vk_vulkan::VkVulkan};
/// # use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
/// # fn exemple(instance: VkHandle, device: VkHandle) -> Result<(), VkLoadError> {
/// let vulkan = VkVulkan::new(VkLibrary::system()?)?;
/// // ... vk_create_instance
/// let vulkan = unsafe { vulkan.for_instance(&instance) }?; // khr_surface(), khr_win32_surface(), ext_debug_utils()
/// // ... vk_create_device
/// let vulkan = unsafe { vulkan.for_device(&device) }?; // khr_swapchain(), et les fonctions directes du pilote
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct VkVulkan {
    vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkan10,
    vk_vulkan_1_1: vk_vulkan_1_1::vk_vulkan::VkVulkan11,
    vk_vulkan_1_2: vk_vulkan_1_2::vk_vulkan::VkVulkan12,
    vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkan13,
    vk_vulkan_1_4: vk_vulkan_1_4::vk_vulkan::VkVulkan14,
    instance_extensions: Arc<InstanceExtensions>,
    khr_swapchain: Option<vk_khr_swapchain::vk_extension::VkKhrSwapchain>,
    library: Arc<VkLibrary>,
}

/// Les extensions d'instance, `None` pour celles qui ne sont pas activées.
///
/// Partagées entre les `VkVulkan` d'une même instance. Le type reste privé : une copie du `Arc` ne peut pas
/// sortir de `VkVulkan`, qui garde la bibliothèque chargée.
#[derive(Debug, Default)]
struct InstanceExtensions {
    khr_surface: Option<vk_khr_surface::vk_extension::VkKhrSurface>,
    khr_win32_surface: Option<vk_khr_surface::vk_extension::VkKhrWin32Surface>,
    ext_debug_utils: Option<vk_debug_utils::vk_extension::VkExtDebugUtils>,
}

impl VkVulkan {
    /// Toutes les fonctions, prises dans la bibliothèque. Utilisable avec n'importe quel device.
    pub fn new(vk_library: VkLibrary) -> Result<Self, VkLoadError> {
        let library = Arc::new(vk_library);
        Self::load(&VkLoader::new(&library), &library, Arc::default())
    }

    /// Les mêmes fonctions, avec en plus celles des extensions activées sur `instance`.
    ///
    /// À appeler une fois après `vk_create_instance`, et avant `for_device`, qui les conserve.
    ///
    /// # Safety
    /// `instance` est valide, et a été créée avec la même bibliothèque.
    pub unsafe fn for_instance(&self, instance: &VkHandle) -> Result<Self, VkLoadError> {
        // Une extension non activée n'a pas de fonctions : l'erreur devient `None`, et l'accesseur la signale.
        // SAFETY: l'appelant garantit `instance`.
        let extensions = InstanceExtensions {
            khr_surface: unsafe { vk_khr_surface::vk_extension::VkKhrSurface::new(&self.vk_vulkan_1_0, instance) }.ok(),
            khr_win32_surface: unsafe { vk_khr_surface::vk_extension::VkKhrWin32Surface::new(&self.vk_vulkan_1_0, instance) }.ok(),
            ext_debug_utils: unsafe { vk_debug_utils::vk_extension::VkExtDebugUtils::new(&self.vk_vulkan_1_0, instance) }.ok(),
        };
        Self::load(&VkLoader::new(&self.library), &self.library, Arc::new(extensions))
    }

    /// Les mêmes fonctions, mais celles de device mènent directement au pilote de `device`. Ajoute aussi celles
    /// des extensions activées sur ce device.
    ///
    /// À appeler une fois après `vk_create_device`, puis à utiliser partout à la place de `self`, avec ce
    /// device seulement. Le device doit être en version 1.3 au moins, sinon `vkCmdBeginRendering` est
    /// introuvable.
    ///
    /// # Safety
    /// `device` est valide, et vient de l'instance donnée à `for_instance`. Les fonctions renvoyées ne servent qu'avec lui.
    pub unsafe fn for_device(&self, device: &VkHandle) -> Result<Self, VkLoadError> {
        let loader = VkLoader::for_device(&self.library, device)?;
        let mut vulkan = Self::load(&loader, &self.library, Arc::clone(&self.instance_extensions))?;
        vulkan.khr_swapchain = vk_khr_swapchain::vk_extension::VkKhrSwapchain::new(&loader).ok();
        Ok(vulkan)
    }

    fn load(loader: &VkLoader, library: &Arc<VkLibrary>, instance_extensions: Arc<InstanceExtensions>) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkan10::new(loader)?,
            vk_vulkan_1_1: vk_vulkan_1_1::vk_vulkan::VkVulkan11::new(loader)?,
            vk_vulkan_1_2: vk_vulkan_1_2::vk_vulkan::VkVulkan12::new(loader)?,
            vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkan13::new(loader)?,
            vk_vulkan_1_4: vk_vulkan_1_4::vk_vulkan::VkVulkan14::new(loader)?,
            instance_extensions,
            khr_swapchain: None,
            library: Arc::clone(library),
        })
    }

    pub fn v1_0(&self) -> &vk_vulkan_1_0::vk_vulkan::VkVulkan10 {
        &self.vk_vulkan_1_0
    }

    pub fn v1_1(&self) -> &vk_vulkan_1_1::vk_vulkan::VkVulkan11 {
        &self.vk_vulkan_1_1
    }

    pub fn v1_2(&self) -> &vk_vulkan_1_2::vk_vulkan::VkVulkan12 {
        &self.vk_vulkan_1_2
    }

    pub fn v1_3(&self) -> &vk_vulkan_1_3::vk_vulkan::VkVulkan13 {
        &self.vk_vulkan_1_3
    }

    pub fn v1_4(&self) -> &vk_vulkan_1_4::vk_vulkan::VkVulkan14 {
        &self.vk_vulkan_1_4
    }

    /// `VK_KHR_surface`, après `for_instance`.
    pub fn khr_surface(&self) -> Result<&vk_khr_surface::vk_extension::VkKhrSurface, VkLoadError> {
        extension(&self.instance_extensions.khr_surface, KHR_SURFACE_NAME)
    }

    /// `VK_KHR_win32_surface`, après `for_instance`.
    pub fn khr_win32_surface(&self) -> Result<&vk_khr_surface::vk_extension::VkKhrWin32Surface, VkLoadError> {
        extension(&self.instance_extensions.khr_win32_surface, KHR_WIN32_SURFACE_NAME)
    }

    /// `VK_EXT_debug_utils`, après `for_instance`.
    pub fn ext_debug_utils(&self) -> Result<&vk_debug_utils::vk_extension::VkExtDebugUtils, VkLoadError> {
        extension(&self.instance_extensions.ext_debug_utils, EXT_DEBUG_UTILS_NAME)
    }

    /// `VK_KHR_swapchain`, après `for_device`.
    pub fn khr_swapchain(&self) -> Result<&vk_khr_swapchain::vk_extension::VkKhrSwapchain, VkLoadError> {
        extension(&self.khr_swapchain, KHR_SWAPCHAIN_EXTENSION_NAME)
    }
}

fn extension<'a, T>(table: &'a Option<T>, name: &'static CStr) -> Result<&'a T, VkLoadError> {
    table.as_ref().ok_or(VkLoadError::Extension { name })
}
