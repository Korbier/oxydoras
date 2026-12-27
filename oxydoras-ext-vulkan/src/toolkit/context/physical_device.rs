use std::ffi::CStr;
use crate::binding::constants::versions::VK_VERSION_1_3;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::DeviceDescription;
use crate::toolkit::context::instance::Instance;
use crate::toolkit::context::surface::Surface;
use crate::wrappers::RawPhysicalDevice;

#[derive(Debug)]
pub struct PhysicalDevice {
    raw_physical_device: RawPhysicalDevice,
}

impl PhysicalDevice {
    /// Tous les GPU de la machine, dans l'ordre donné par Vulkan.
    pub fn enumerate(instance: &Instance) -> Result<Vec<Self>, VkError> {
        Ok(RawPhysicalDevice::enumerate(instance.raw())?.into_iter().map(|raw_physical_device| Self { raw_physical_device }).collect())
    }

    pub fn raw(&self) -> &RawPhysicalDevice {
        &self.raw_physical_device
    }

    /// Le nom du GPU, son type et ses limites, comme l'alignement des uniform buffers ou l'anisotropie maximale.
    pub fn properties(&self) -> &VkPhysicalDeviceProperties {
        self.raw_physical_device.properties()
    }

    pub fn find_memory_type(&self, type_filter: u32, properties: VkMemoryPropertyFlags) -> Result<u32, VkError> {
        let memory_properties = self.raw_physical_device.memory_properties();

        for i in 0..memory_properties.memory_type_count {
            if (type_filter & (1 << i)) != 0 && (memory_properties.memory_types[i as usize].property_flags & properties) == properties {
                return Ok(i);
            }
        }

        Err(VkError::DeviceNoSuitableMemoryType { type_filter, properties })
    }

    pub fn supports_extension(&self, extension_name: &CStr) -> bool {
        self.raw_physical_device.extension_properties().iter().any(|properties| properties.name() == extension_name)
    }

    /// Une image dessinée par cette famille de queues peut-elle s'afficher sur `surface` ? `surface` vient de la même instance.
    pub fn supports_present(&self, surface: &Surface, queue_family_index: u32) -> Result<bool, VkError> {
        assert!((queue_family_index as usize) < self.raw_physical_device.queue_families().len(), "famille de queues inconnue : {queue_family_index}");

        let mut supported = VkBool32::VK_FALSE;
        // SAFETY: les deux handles sont valides tant que `self` et `surface` existent, et la famille existe, vérifié au-dessus.
        unsafe { surface.raw().instance().vulkan().khr_surface()?.vk_get_physical_device_surface_support_khr(&self.raw_physical_device.handle(), queue_family_index, surface.handle(), &mut supported) }.into_result()?;
        Ok(supported.as_bool())
    }

    pub fn supports_sampler_anisotropy(&self) -> bool {
        self.raw_physical_device.features().sampler_anisotropy.as_bool()
    }

    pub fn supports_multi_draw_indirect(&self) -> bool {
        self.raw_physical_device.features().multi_draw_indirect.as_bool()
    }

    pub fn supports_draw_indirect_first_instance(&self) -> bool {
        self.raw_physical_device.features().draw_indirect_first_instance.as_bool()
    }

    /// Vérifie que le GPU supporte toutes les options "descriptor indexing" que `Device` active avec
    /// `use_bindless_descriptor`.
    pub fn supports_descriptor_indexing(&self) -> bool {
        let features = self.raw_physical_device.descriptor_indexing_features();

        features.runtime_descriptor_array.as_bool()
            && features.descriptor_binding_partially_bound.as_bool()
            && features.descriptor_binding_update_unused_while_pending.as_bool()
            && features.descriptor_binding_sampled_image_update_after_bind.as_bool()
            && features.descriptor_binding_storage_buffer_update_after_bind.as_bool()
            && features.shader_sampled_image_array_non_uniform_indexing.as_bool()
    }

    /// Renvoie une erreur qui dit ce qui manque au GPU : version de Vulkan, extension ou option. Les familles de queues ne
    /// sont pas vérifiées.
    pub fn check_support(&self, description: &DeviceDescription) -> Result<(), VkError> {
        // Le moteur se sert des fonctions de Vulkan 1.3. Cette version garantit aussi le dynamic rendering et `synchronization2`.
        let version = self.raw_physical_device.properties().api_version;
        if version < VK_VERSION_1_3 {
            return Err(VkError::PhysicalDeviceVersionTooOld { version });
        }

        for extension in description.extensions {
            if !self.supports_extension(extension.as_c_str()) {
                return Err(VkError::PhysicalDeviceExtensionNotSupported { extension: extension.as_c_str().to_string_lossy().into_owned() });
            }
        }

        let features = [
            ("bindless descriptor", description.use_bindless_descriptor, self.supports_descriptor_indexing()),
            ("sampler anisotropy", description.use_sampler_anisotropy, self.supports_sampler_anisotropy()),
            ("multi draw indirect", description.use_multi_draw_indirect, self.supports_multi_draw_indirect()),
            ("draw indirect first instance", description.use_draw_indirect_first_instance, self.supports_draw_indirect_first_instance()),
        ];
        match features.into_iter().find(|(_, wanted, supported)| *wanted && !*supported) {
            Some((feature, ..)) => Err(VkError::PhysicalDeviceFeatureNotSupported { feature }),
            None => Ok(()),
        }
    }
}
