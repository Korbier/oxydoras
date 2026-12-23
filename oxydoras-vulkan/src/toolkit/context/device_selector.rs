use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceType;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::DeviceDescription;
use crate::toolkit::context::physical_device::PhysicalDevice;
use crate::wrappers::instance::RawInstance;
use crate::wrappers::surface::RawSurface;

pub struct DeviceSelector;

impl DeviceSelector {
    /// Choisit un GPU qui propose les options demandées et sait présenter sur `surface`. Une carte graphique passe avant un
    /// GPU intégré.
    ///
    /// Les familles de queues données dans `description` sont ignorées : la description renvoyée contient les bonnes, et
    /// convient à `Device::new`. Sans `surface`, par exemple pour un calcul sans fenêtre, la présentation n'est pas vérifiée.
    ///
    /// Si aucun GPU ne convient, l'erreur est celle du meilleur : version de Vulkan, extension, option ou queue absente.
    pub fn select<'a>(instance: &Arc<RawInstance>, surface: Option<&RawSurface>, description: &DeviceDescription<'a>) -> Result<(PhysicalDevice, DeviceDescription<'a>), VkError> {
        let mut physical_devices = PhysicalDevice::enumerate(instance)?;
        physical_devices.sort_by_key(|physical_device| DeviceSelector::rank(physical_device.raw_physical_device().properties().device_type));

        let mut first_error = None;
        for physical_device in physical_devices {
            match DeviceSelector::complete(&physical_device, surface, description) {
                Ok(description) => return Ok((physical_device, description)),
                Err(error) => first_error = first_error.or(Some(error)),
            }
        }
        Err(first_error.unwrap_or(VkError::DeviceNotFound))
    }

    /// Vérifie que le GPU convient, et ajoute ses familles de queues à la description.
    fn complete<'a>(physical_device: &PhysicalDevice, surface: Option<&RawSurface>, description: &DeviceDescription<'a>) -> Result<DeviceDescription<'a>, VkError> {
        physical_device.check_support(description)?;

        let mut graphic_families = Vec::new();
        let mut present_families = Vec::new();
        for (index, family) in (0..).zip(physical_device.raw_physical_device().queue_families()) {
            // Vulkan garantit qu'un GPU qui sait dessiner a une famille qui sait aussi calculer.
            let flags = family.properties.queue_flags;
            if flags.is_graphics() && flags.is_compute() {
                graphic_families.push(index);
            }
            if surface.map_or(Ok(true), |surface| physical_device.supports_present(surface, index))? {
                present_families.push(index);
            }
        }

        let first_graphic_family = *graphic_families.first().ok_or(VkError::DeviceGraphicQueueNotSupported)?;
        let first_present_family = *present_families.first().ok_or(VkError::DevicePresentQueueNotSupported)?;

        // Une seule famille pour tout si possible : rien à transférer de l'une à l'autre.
        let shared_family = graphic_families.iter().copied().find(|family| present_families.contains(family));
        let graphic_queue_family = shared_family.unwrap_or(first_graphic_family);
        let present_queue_family = shared_family.unwrap_or(first_present_family);

        // Une famille qui sait dessiner sait toujours copier.
        Ok(DeviceDescription {
            graphic_queue_family,
            transfer_queue_family: graphic_queue_family,
            compute_queue_family: graphic_queue_family,
            present_queue_family,
            ..*description
        })
    }

    /// Le plus petit passe en premier.
    fn rank(device_type: VkPhysicalDeviceType) -> u32 {
        match device_type {
            VkPhysicalDeviceType::PHYSICAL_DEVICE_TYPE_DISCRETE_GPU => 0,
            VkPhysicalDeviceType::PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU => 1,
            VkPhysicalDeviceType::PHYSICAL_DEVICE_TYPE_VIRTUAL_GPU => 2,
            VkPhysicalDeviceType::PHYSICAL_DEVICE_TYPE_CPU => 4,
            _ => 3,
        }
    }
}
