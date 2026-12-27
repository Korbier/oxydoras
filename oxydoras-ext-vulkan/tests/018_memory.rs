//! Exemple : plusieurs buffers et images de toolkit qui se partagent la mémoire du GPU.
//!
//! Vulkan limite le nombre d'allocations. `Device` confie donc la mémoire à VMA, qui réserve de gros blocs. `Buffer::new` et
//! `Image::new` en prennent chacun une portion. `021_vma.rs` montre VMA lui-même.

mod common;

use std::ffi::CStr;
use std::sync::Mutex;

use common::load_vulkan;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageViewType};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D, VkExtent3D};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_ext_vulkan::toolkit::context::instance::{DebuggerDescription, Instance, InstanceDescription};
use oxydoras_ext_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription, ImageViewDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(severity: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut std::ffi::c_void) -> VkBool32 {
    let faults = VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
    if faults.contains(severity) {
        // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
        let message = unsafe { CStr::from_ptr((*data).p_message) };
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(message.to_string_lossy().into_owned());
        }
    }
    VkBool32::VK_FALSE
}

#[test]
fn shares_the_memory() -> Result<(), VkError> {
    let vulkan = load_vulkan();
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = unsafe { DebuggerDescription::new(receive) };
    let instance = Instance::new(&vulkan, &InstanceDescription { application_name: c"partage de la mémoire", application_version: 1, extensions: &[], debugger: Some(debugger) })?;

    let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
    let family = physical_device.raw().queue_families().iter().position(|family| family.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
    let description = DeviceDescription {
        graphic_queue_family: family,
        transfer_queue_family: family,
        compute_queue_family: family,
        present_queue_family: family,
        ..Default::default()
    };
    let device = Device::new(physical_device, &description)?;

    share_between_buffers(&device)?;
    share_between_images(&device)?;

    // Un buffer peut survivre au device de toolkit.
    let mut buffer = create_buffer(&device, 100)?;
    drop(device);
    buffer.map_and_write(&[1u8; 100])?;
    assert_eq!(buffer.read()?, [1; 100]);

    drop(buffer);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

fn share_between_buffers(device: &Device) -> Result<(), VkError> {
    let mut buffers = (0..100).map(|_| create_buffer(device, 100)).collect::<Result<Vec<_>, _>>()?;
    let memory = buffers[0].raw_allocation().device_memory();
    assert!(buffers.iter().all(|buffer| buffer.raw_allocation().device_memory() == memory), "une seule allocation pour tous");

    // Tous mappés en même temps, et chacun écrit chez lui.
    for (value, buffer) in (0u8..).zip(&mut buffers) {
        buffer.map_and_write(&[value; 100])?;
    }
    for (value, buffer) in (0u8..).zip(&buffers) {
        assert_eq!(buffer.read()?, [value; 100]);
    }

    // `unmap` ne concerne que ce buffer, pas ses voisins.
    buffers[1].unmap();
    assert!(matches!(buffers[1].read(), Err(VkError::BufferNotMapped)));
    assert_eq!(buffers[2].read()?, [2; 100]);

    // `map_and_write` rend le buffer de nouveau accessible, puis écrit. Sur un buffer déjà mappé, il ne fait qu'écrire.
    buffers[1].map_and_write(&[7u8; 100])?;
    assert_eq!(buffers[1].read()?, [7; 100]);
    buffers[1].map_and_write(&[8u8; 50])?;
    assert_eq!(buffers[1].read()?, [[8; 50], [7; 50]].concat());

    // Une écriture qui déborde est refusée, sans rien écrire. Le buffer reste mappé.
    buffers[1].unmap();
    assert!(matches!(buffers[1].map_and_write(&[9u8; 101]), Err(VkError::BufferWriteOutOfBounds { offset: 0, write_size: 101, buffer_size: 100 })));
    assert_eq!(buffers[1].read()?, [[8; 50], [7; 50]].concat());

    // Un gros buffer ne tient pas dans le premier bloc : VMA en réserve un autre.
    let large = create_buffer(device, 40 * 1024 * 1024)?;
    assert!(large.raw_allocation().device_memory() != memory);

    // Chaque buffer rend sa place en partant.
    assert_eq!(allocation_count(device), 101);
    buffers.remove(50);
    assert_eq!(allocation_count(device), 100);
    drop((buffers, large));
    assert_eq!(allocation_count(device), 0);
    Ok(())
}

fn share_between_images(device: &Device) -> Result<(), VkError> {
    let buffer = create_buffer(device, 100)?;
    let (image, neighbor) = (create_image(device)?, create_image(device)?);
    assert!(image.raw_allocation().device_memory() == neighbor.raw_allocation().device_memory());

    // Buffers et images peuvent partager un bloc : VMA garde l'écart que Vulkan demande entre eux.
    let allocations = [buffer.raw_allocation(), image.raw_allocation(), neighbor.raw_allocation()];
    for (index, a) in allocations.iter().enumerate() {
        for b in &allocations[index + 1..] {
            let disjoint = a.offset() + a.size() <= b.offset() || b.offset() + b.size() <= a.offset();
            assert!(a.device_memory() != b.device_memory() || disjoint, "deux ressources se chevauchent");
        }
    }

    // Une vue garde l'image en vie : sa place ne se libère qu'avec la vue.
    let description = ImageViewDescription {
        view_type: VkImageViewType::VK_IMAGE_VIEW_TYPE_2D,
        image_subresource_range: VkImageSubresourceRange {
            aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
            layer_count: 1,
            level_count: 1,
            ..Default::default()
        },
    };
    let view = image.create_view(&description)?;
    drop(image);
    assert_eq!(allocation_count(device), 3);
    drop(view);
    assert_eq!(allocation_count(device), 2);
    Ok(())
}

/// Les ressources qui occupent la mémoire en ce moment.
fn allocation_count(device: &Device) -> u32 {
    device.memory_budgets().iter().map(|memory| memory.statistics.allocation_count).sum()
}

fn create_buffer(device: &Device, size: u64) -> Result<Buffer, VkError> {
    Buffer::new(device, &BufferDescription::new(size, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT), MemoryAccess::CpuWrite)
}

fn create_image(device: &Device) -> Result<Image, VkError> {
    let description = ImageDescription {
        format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
        extent: VkExtent3D::from(VkExtent2D::new(64, 64)),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
        ..Default::default()
    };
    Image::new(device, &description, MemoryAccess::Gpu)
}
