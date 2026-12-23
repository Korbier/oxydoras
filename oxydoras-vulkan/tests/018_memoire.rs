//! Exemple : plusieurs buffers et images de toolkit qui se partagent la mémoire du GPU.
//!
//! Vulkan limite le nombre d'allocations. `Device` confie donc la mémoire à VMA, qui réserve de gros blocs. `Buffer::new` et
//! `Image::new` en prennent chacun une portion. `021_vma.rs` montre VMA lui-même.

mod commun;

use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use commun::charger_vulkan;
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageViewType};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkMemoryPropertyFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D, VkExtent3D};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::wrappers::buffer::RawBufferDescription;
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::image::RawImageDescription;
use oxydoras_vulkan::wrappers::image_view::RawImageViewDescription;
use oxydoras_vulkan::wrappers::instance::{RawInstance, RawInstanceDescription};

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn recevoir(severite: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, donnees: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut std::ffi::c_void) -> VkBool32 {
    let fautes = VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
    if fautes.contains(severite) {
        // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
        let message = unsafe { CStr::from_ptr((*donnees).p_message) };
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(message.to_string_lossy().into_owned());
        }
    }
    VkBool32::VK_FALSE
}

#[test]
fn partage_la_memoire() -> Result<(), VkError> {
    let vulkan = charger_vulkan();
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"partage de la mémoire",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
        debugger: None,
    };
    let instance = Arc::new(RawInstance::new(&vulkan, &description)?);
    // SAFETY: `recevoir` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = RawDebugger::new(&instance, &unsafe { RawDebuggerDescription::new(recevoir) })?;

    let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
    let famille = physical_device.raw_physical_device().queue_families().iter().position(|famille| famille.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
    let description = DeviceDescription {
        graphic_queue_family: famille,
        transfer_queue_family: famille,
        compute_queue_family: famille,
        present_queue_family: famille,
        ..Default::default()
    };
    let device = Device::new(physical_device, &description)?;

    partager_entre_buffers(&device)?;
    partager_entre_images(&device)?;

    // Un buffer peut survivre au device de toolkit.
    let mut buffer = creer_buffer(&device, 100)?;
    drop(device);
    buffer.map()?;
    buffer.write(&[1u8; 100])?;
    assert_eq!(buffer.read()?, [1; 100]);

    drop(buffer);
    drop(debugger);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

fn partager_entre_buffers(device: &Device) -> Result<(), VkError> {
    let mut buffers = (0..100).map(|_| creer_buffer(device, 100)).collect::<Result<Vec<_>, _>>()?;
    let memoire = buffers[0].raw_allocation().device_memory();
    assert!(buffers.iter().all(|buffer| buffer.raw_allocation().device_memory() == memoire), "une seule allocation pour tous");

    // Tous mappés en même temps, et chacun écrit chez lui.
    for (valeur, buffer) in (0u8..).zip(&mut buffers) {
        buffer.map()?;
        buffer.write(&[valeur; 100])?;
    }
    for (valeur, buffer) in (0u8..).zip(&buffers) {
        assert_eq!(buffer.read()?, [valeur; 100]);
    }

    // `unmap` ne concerne que ce buffer, pas ses voisins.
    buffers[1].unmap();
    assert!(matches!(buffers[1].read(), Err(VkError::BufferNotMapped)));
    assert_eq!(buffers[2].read()?, [2; 100]);

    // Un gros buffer ne tient pas dans le premier bloc : VMA en réserve un autre.
    let gros = creer_buffer(device, 40 * 1024 * 1024)?;
    assert!(gros.raw_allocation().device_memory() != memoire);

    // Chaque buffer rend sa place en partant.
    assert_eq!(nombre_allocations(device), 101);
    buffers.remove(50);
    assert_eq!(nombre_allocations(device), 100);
    drop((buffers, gros));
    assert_eq!(nombre_allocations(device), 0);
    Ok(())
}

fn partager_entre_images(device: &Device) -> Result<(), VkError> {
    let buffer = creer_buffer(device, 100)?;
    let (image, voisine) = (creer_image(device)?, creer_image(device)?);
    assert!(image.raw_allocation().device_memory() == voisine.raw_allocation().device_memory());

    // Buffers et images peuvent partager un bloc : VMA garde l'écart que Vulkan demande entre eux.
    let allocations = [buffer.raw_allocation(), image.raw_allocation(), voisine.raw_allocation()];
    for (index, a) in allocations.iter().enumerate() {
        for b in &allocations[index + 1..] {
            let separees = a.offset() + a.size() <= b.offset() || b.offset() + b.size() <= a.offset();
            assert!(a.device_memory() != b.device_memory() || separees, "deux ressources se chevauchent");
        }
    }

    // Une vue garde l'image en vie : sa place ne se libère qu'avec la vue.
    let description = RawImageViewDescription {
        view_type: VkImageViewType::VK_IMAGE_VIEW_TYPE_2D,
        image_subresource_range: VkImageSubresourceRange {
            aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
            layer_count: 1,
            level_count: 1,
            ..Default::default()
        },
    };
    let vue = image.create_view(&description)?;
    drop(image);
    assert_eq!(nombre_allocations(device), 3);
    drop(vue);
    assert_eq!(nombre_allocations(device), 2);
    Ok(())
}

/// Les ressources qui occupent la mémoire en ce moment.
fn nombre_allocations(device: &Device) -> u32 {
    device.raw_allocator().heap_budgets().iter().map(|memoire| memoire.statistics.allocation_count).sum()
}

fn creer_buffer(device: &Device, taille: u64) -> Result<Buffer, VkError> {
    Buffer::new(device, &RawBufferDescription::new(taille, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT))
}

fn creer_image(device: &Device) -> Result<Image, VkError> {
    let description = RawImageDescription {
        format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
        extent: VkExtent3D::from(VkExtent2D::new(64, 64)),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
        memory_properties: VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,
        ..Default::default()
    };
    Image::new(device, &description)
}
