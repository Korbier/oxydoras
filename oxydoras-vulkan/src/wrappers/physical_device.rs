use std::sync::Arc;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_extension_properties::VkExtensionProperties;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;
use crate::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;
use crate::binding::vk_vulkan_1_1::vk_queue_family_properties_2::VkQueueFamilyProperties2;
use crate::binding::vk_vulkan_1_0::vk_physical_device_memory_properties::VkPhysicalDeviceMemoryProperties;
use crate::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use crate::binding::vk_vulkan_1_3::vk_physical_device_synchronization_2_features::VkPhysicalDeviceSynchronization2Features;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::RawInstance;

/// Un GPU et ce qu'il sait faire. Pas de `Drop` : il appartient à l'instance.
#[derive(Debug)]
pub struct RawPhysicalDevice {
    pub(crate) vk_handle: VkHandle,
    instance: Arc<RawInstance>,

    pub(crate) extension_properties: Vec<VkExtensionProperties>,
    pub(crate) queue_families: Vec<VkQueueFamilyProperties2>,
    pub(crate) memory_properties: VkPhysicalDeviceMemoryProperties,

    pub(crate) properties: VkPhysicalDeviceProperties,
    pub(crate) features: VkPhysicalDeviceFeatures,
    pub(crate) dynamic_rendering_features: VkPhysicalDeviceDynamicRenderingFeatures<'static>,
    pub(crate) synchronization2_features: VkPhysicalDeviceSynchronization2Features<'static>,
    pub(crate) descriptor_indexing_features: VkPhysicalDeviceDescriptorIndexingFeatures<'static>,
}

impl RawPhysicalDevice {
    /// Tous les GPU de la machine, dans l'ordre donné par Vulkan.
    pub fn enumerate(instance: &Arc<RawInstance>) -> Result<Vec<Self>, VkError> {
        instance.enumerate_physical_devices()?.into_iter().map(|handle| Self::from_handle(instance, handle)).collect()
    }

    /// Privée : `physical_device_handle` doit venir de `instance`.
    fn from_handle(instance: &Arc<RawInstance>, physical_device_handle: VkHandle) -> Result<Self, VkError> {
        let vk_vulkan = instance.vulkan();
        let (features, dynamic_rendering_features, descriptor_indexing_features) = Self::retrieve_features(vk_vulkan, &physical_device_handle);

        Ok(RawPhysicalDevice {
            vk_handle: physical_device_handle,
            instance: Arc::clone(instance),
            // SAFETY: `physical_device_handle` vient de cette instance, voir `from_handle`.
            extension_properties: unsafe { vk_vulkan.v1_0().vk_enumerate_device_extension_properties(&physical_device_handle) }?,
            // SAFETY: `physical_device_handle` vient de cette instance, voir `from_handle`.
            queue_families: unsafe { vk_vulkan.v1_1().vk_get_physical_device_queue_family_properties_2(&physical_device_handle) },
            memory_properties: Self::retrieve_memory_properties(vk_vulkan, &physical_device_handle),
            properties: Self::retrieve_properties(vk_vulkan, &physical_device_handle),
            features,
            dynamic_rendering_features,
            synchronization2_features: Self::retrieve_synchronization2_features(vk_vulkan, &physical_device_handle),
            descriptor_indexing_features,
        })
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    pub(crate) fn instance(&self) -> &Arc<RawInstance> {
        &self.instance
    }

    pub fn properties(&self) -> &VkPhysicalDeviceProperties {
        &self.properties
    }

    pub fn features(&self) -> &VkPhysicalDeviceFeatures {
        &self.features
    }

    pub fn queue_families(&self) -> &[VkQueueFamilyProperties2] {
        &self.queue_families
    }

    pub fn dynamic_rendering_features(&self) -> &VkPhysicalDeviceDynamicRenderingFeatures<'static> {
        &self.dynamic_rendering_features
    }

    pub fn synchronization2_features(&self) -> &VkPhysicalDeviceSynchronization2Features<'static> {
        &self.synchronization2_features
    }

    pub fn descriptor_indexing_features(&self) -> &VkPhysicalDeviceDescriptorIndexingFeatures<'static> {
        &self.descriptor_indexing_features
    }

    pub fn extension_properties(&self) -> &[VkExtensionProperties] {
        &self.extension_properties
    }

    pub fn memory_properties(&self) -> &VkPhysicalDeviceMemoryProperties {
        &self.memory_properties
    }
}

impl RawPhysicalDevice {
    /// Un appel par structure : chaînées ensemble, elles garderaient dans leur `p_next` l'adresse d'une variable locale
    /// qui n'existe plus au retour. Seule dans sa chaîne, une structure garde un `p_next` nul.
    fn retrieve_features(vk_vulkan: &VkVulkan, physical_device_handle: &VkHandle) -> (VkPhysicalDeviceFeatures, VkPhysicalDeviceDynamicRenderingFeatures<'static>, VkPhysicalDeviceDescriptorIndexingFeatures<'static>) {
        let mut dynamic_rendering_features = VkPhysicalDeviceDynamicRenderingFeatures::default();
        let mut features = VkPhysicalDeviceFeatures2::default().push_next(&mut dynamic_rendering_features);
        // SAFETY: `physical_device_handle` vient de cette instance, voir `from_handle`.
        unsafe { vk_vulkan.v1_1().vk_get_physical_device_features_2(physical_device_handle, &mut features) };

        let mut descriptor_indexing_features = VkPhysicalDeviceDescriptorIndexingFeatures::default();
        let mut features = VkPhysicalDeviceFeatures2::default().push_next(&mut descriptor_indexing_features);
        // SAFETY: `physical_device_handle` vient de cette instance, voir `from_handle`.
        unsafe { vk_vulkan.v1_1().vk_get_physical_device_features_2(physical_device_handle, &mut features) };
        let features = features.features;

        (features, dynamic_rendering_features, descriptor_indexing_features)
    }

    /// Comme dans `retrieve_features`, la structure est seule dans sa chaîne.
    fn retrieve_synchronization2_features(vk_vulkan: &VkVulkan, physical_device_handle: &VkHandle) -> VkPhysicalDeviceSynchronization2Features<'static> {
        let mut synchronization2_features = VkPhysicalDeviceSynchronization2Features::default();
        let mut features = VkPhysicalDeviceFeatures2::default().push_next(&mut synchronization2_features);
        // SAFETY: `physical_device_handle` vient de cette instance, voir `from_handle`.
        unsafe { vk_vulkan.v1_1().vk_get_physical_device_features_2(physical_device_handle, &mut features) };
        synchronization2_features
    }

    fn retrieve_memory_properties(vk_vulkan: &VkVulkan, physical_device_handle: &VkHandle) -> VkPhysicalDeviceMemoryProperties {
        let mut memory_properties = VkPhysicalDeviceMemoryProperties::default();
        // SAFETY: `physical_device_handle` vient de cette instance, voir `from_handle`.
        unsafe { vk_vulkan.v1_0().vk_get_physical_device_memory_properties(physical_device_handle, &mut memory_properties) };
        memory_properties
    }

    fn retrieve_properties(vk_vulkan: &VkVulkan, physical_device_handle: &VkHandle) -> VkPhysicalDeviceProperties {
        let mut properties = VkPhysicalDeviceProperties::default();
        // SAFETY: `physical_device_handle` vient de cette instance, voir `from_handle`.
        unsafe { vk_vulkan.v1_0().vk_get_physical_device_properties(physical_device_handle, &mut properties) };
        properties
    }
}
