use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use std::collections::HashSet;
use std::sync::Arc;
use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_synchronization_2_features::VkPhysicalDeviceSynchronization2Features;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::RawInstance;
use crate::wrappers::physical_device::RawPhysicalDevice;

/// Priorités des queues : `static` pour que le pointeur reste valide jusqu'à `vkCreateDevice`.
static QUEUE_PRIORITIES: [f32; 1] = [1.0];

#[derive(Debug)]
pub struct RawDeviceDescription<'a> {
    pub enabled_extensions: &'a [VkName<'a>],
    pub enabled_features: &'a VkPhysicalDeviceFeatures,
    pub descriptor_indexing_features: VkPhysicalDeviceDescriptorIndexingFeatures<'a>,
    pub dynamic_rendering_features: VkPhysicalDeviceDynamicRenderingFeatures<'a>,
    pub synchronization2_features: VkPhysicalDeviceSynchronization2Features<'a>,
    pub graphic_queue_family: u32,
    pub transfer_queue_family: u32,
    pub compute_queue_family: u32,
    pub present_queue_family: u32,
}

#[derive(Debug)]
pub struct RawDevice {
    vulkan: VkVulkan,
    pub(crate) vk_handle: VkHandle,
    /// Les familles dont le device a créé une queue.
    queue_families: Vec<u32>,
    physical_device: VkHandle,
    instance: Arc<RawInstance>,
}

impl RawDevice {
    /// La description est donnée par valeur, contrairement aux autres : Vulkan chaîne les options en écrivant dedans.
    pub fn new(physical_device: &RawPhysicalDevice, mut device_description: RawDeviceDescription) -> Result<Self, VkError> {
        let instance = physical_device.instance();
        let queue_families = RawDevice::list_queue_families(&device_description);
        let device_queue_create_infos = RawDevice::create_queue_create_infos(&queue_families);
        let device_create_info = RawDevice::create_device_create_info(&mut device_description, &device_queue_create_infos);

        let mut vk_handle = VkHandle::default();
        // SAFETY: `physical_device` est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { instance.vulkan().v1_0().vk_create_device(&physical_device.vk_handle, &device_create_info, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        // Les fonctions de ce device, et celles de ses extensions.
        // SAFETY: le device vient d'être créé, avec cette instance.
        let vulkan = match unsafe { instance.vulkan().for_device(&vk_handle) } {
            Ok(vulkan) => vulkan,
            Err(erreur) => {
                // `Self` n'existe pas encore, donc `Drop` ne passera pas
                // SAFETY: le device vient d'être créé, et rien ne s'en sert encore.
                unsafe { instance.vulkan().v1_0().vk_destroy_device(&vk_handle) };
                return Err(erreur.into());
            }
        };

        Ok(Self { instance: Arc::clone(instance), physical_device: physical_device.vk_handle, vulkan, vk_handle, queue_families })
    }

    pub fn vulkan(&self) -> &VkVulkan {
        &self.vulkan
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }
}

impl Drop for RawDevice {
    fn drop(&mut self) {
        // SAFETY: chaque objet créé avec le device garde un `Arc` vers lui : ils sont déjà tous détruits. Le GPU doit avoir fini : voir `wrappers`.
        unsafe { self.vulkan.v1_0().vk_destroy_device(&self.vk_handle) }
    }
}

impl RawDevice {
    pub(crate) fn instance(&self) -> &Arc<RawInstance> {
        &self.instance
    }

    pub(crate) fn physical_device_handle(&self) -> VkHandle {
        self.physical_device
    }

    pub(crate) fn has_queue_family(&self, queue_family_index: u32) -> bool {
        self.queue_families.contains(&queue_family_index)
    }

    pub fn wait_idle(&self) -> Result<(), VkError> {
        // SAFETY: le device est valide tant que `self` existe. Il n'est pas `Send` : un seul thread se sert de ses queues.
        unsafe { self.vulkan.v1_0().vk_device_wait_idle(&self.vk_handle) }.into_result()
    }
}

impl RawDevice {
    /// Une seule entrée par famille : Vulkan refuse les doublons.
    fn list_queue_families(device_description: &RawDeviceDescription) -> Vec<u32> {
        let mut device_indices: HashSet<u32> = HashSet::new();
        device_indices.insert(device_description.graphic_queue_family);
        device_indices.insert(device_description.transfer_queue_family);
        device_indices.insert(device_description.present_queue_family);
        device_indices.insert(device_description.compute_queue_family);

        device_indices.into_iter().collect()
    }

    fn create_queue_create_infos(queue_families: &[u32]) -> Vec<VkDeviceQueueCreateInfo<'static>> {
        queue_families.iter().map(|index| VkDeviceQueueCreateInfo::default().queue_family_index(*index).queue_priorities(&QUEUE_PRIORITIES)).collect()
    }

    /// `&mut` car `push_next` écrit dans les options pour les chaîner entre elles.
    fn create_device_create_info<'a>(device_description: &'a mut RawDeviceDescription<'_>, device_queue_create_infos: &'a [VkDeviceQueueCreateInfo<'a>]) -> VkDeviceCreateInfo<'a> {
        VkDeviceCreateInfo::default()
            .queue_create_infos(device_queue_create_infos)
            .enabled_extension_names(device_description.enabled_extensions)
            .enabled_features(device_description.enabled_features)
            .push_next(&mut device_description.descriptor_indexing_features)
            .push_next(&mut device_description.dynamic_rendering_features)
            .push_next(&mut device_description.synchronization2_features)
    }
}
