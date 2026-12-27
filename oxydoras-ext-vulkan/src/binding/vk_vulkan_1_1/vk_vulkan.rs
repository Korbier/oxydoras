use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;
use crate::binding::vk_vulkan_1_1::vk_physical_device_properties_2::VkPhysicalDeviceProperties2;
use crate::binding::vk_vulkan_1_1::vk_queue_family_properties_2::VkQueueFamilyProperties2;
use crate::binding::two_step_call_void;

#[derive(Debug)]
pub struct VkVulkan11 {
    vk_get_physical_device_properties_2: VkGetPhysicalDeviceProperties2,
    vk_get_physical_device_features_2: VkGetPhysicalDeviceFeatures2,
    vk_get_physical_device_queue_family_properties_2: VkGetPhysicalDeviceQueueFamilyProperties2,
}

impl VkVulkan11 {
    pub(crate) fn new(loader: &VkLoader) -> Result<Self, VkLoadError> {
        // SAFETY: chaque type est la signature de la fonction demandée.
        Ok(Self {
            vk_get_physical_device_properties_2: unsafe { loader.get(c"vkGetPhysicalDeviceProperties2")? },
            vk_get_physical_device_features_2: unsafe { loader.get(c"vkGetPhysicalDeviceFeatures2")? },
            vk_get_physical_device_queue_family_properties_2: unsafe { loader.get(c"vkGetPhysicalDeviceQueueFamilyProperties2")? },
        })
    }
}

type VkGetPhysicalDeviceProperties2 = unsafe extern "system" fn(physical_device: *const u8, p_properties: &mut VkPhysicalDeviceProperties2);

type VkGetPhysicalDeviceFeatures2 = unsafe extern "system" fn(physical_device: *const u8, p_properties: &mut VkPhysicalDeviceFeatures2);

type VkGetPhysicalDeviceQueueFamilyProperties2 = unsafe extern "system" fn(physical_device: *const u8, p_queue_family_property_count: *mut u32, p_queue_family_properties: *mut VkQueueFamilyProperties2);

// SAFETY (tous les appels de ce bloc) : chaque fonction vient de `new`, avec sa signature, et la bibliothèque reste
// chargée tant que `VkVulkan` existe. Les pointeurs viennent de références ou de slices valides pendant l'appel. La
// validité des handles et l'ordre des appels sont garantis par l'appelant : voir `# Safety` sur chaque fonction.
impl VkVulkan11 {
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceProperties2.html>"]
    /// # Safety
    /// `handle` vient d'une instance encore valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_physical_device_properties_2(&self, handle: &VkHandle, physical_device_properties: &mut VkPhysicalDeviceProperties2) {
        unsafe { (self.vk_get_physical_device_properties_2)(handle.raw_ptr(), physical_device_properties) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceFeatures2.html>"]
    /// # Safety
    /// `handle` vient d'une instance encore valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_physical_device_features_2(&self, handle: &VkHandle, physical_device_features: &mut VkPhysicalDeviceFeatures2) {
        unsafe { (self.vk_get_physical_device_features_2)(handle.raw_ptr(), physical_device_features) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceQueueFamilyProperties2.html>"]
    /// # Safety
    /// `physical_device` vient d'une instance encore valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_physical_device_queue_family_properties_2(&self, physical_device: &VkHandle) -> Vec<VkQueueFamilyProperties2> {
        two_step_call_void(|count, data| unsafe { (self.vk_get_physical_device_queue_family_properties_2)(physical_device.raw_ptr(), count, data) })
    }
}
