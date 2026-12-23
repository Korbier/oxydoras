//! Exemple : confier la mémoire à VMA (Vulkan Memory Allocator) avec les wrappers, sans passer par `Buffer` et `Image` de
//! toolkit. Puis lui demander combien de mémoire il reste.

mod commun;

use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use commun::charger_vulkan;
use oxydoras_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, EXT_MEMORY_BUDGET_NAME};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageUsageFlags, VkMemoryPropertyFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D, VkExtent3D};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::wrappers::allocation::MemoryAccess;
use oxydoras_vulkan::wrappers::allocator::{RawAllocator, RawAllocatorDescription};
use oxydoras_vulkan::wrappers::buffer::{RawBuffer, RawBufferDescription};
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::device_memory::{RawDeviceMemory, RawDeviceMemoryDescription};
use oxydoras_vulkan::wrappers::image::{RawImage, RawImageDescription};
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
fn confie_la_memoire_a_vma() -> Result<(), VkError> {
    let vulkan = charger_vulkan();
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"vma",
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
    let nombre_memoires = physical_device.raw_physical_device().memory_properties().memory_heap_count as usize;

    // Avec cette extension, le pilote dit lui-même ce qu'il reste de mémoire. Sans elle, VMA l'estime.
    let use_memory_budget = physical_device.supports_extension(EXT_MEMORY_BUDGET_NAME);
    let extensions = if use_memory_budget { vec![VkName::new(EXT_MEMORY_BUDGET_NAME)] } else { vec![] };
    let description = DeviceDescription {
        graphic_queue_family: famille,
        transfer_queue_family: famille,
        compute_queue_family: famille,
        present_queue_family: famille,
        extensions: &extensions,
        ..Default::default()
    };
    let device = Device::new(physical_device, &description)?;

    // `Device` a déjà le sien, `device.raw_allocator()`. On en crée un autre pour l'exemple.
    for use_memory_budget in [false, use_memory_budget] {
        let allocator = Arc::new(RawAllocator::new(device.raw(), &RawAllocatorDescription { use_memory_budget })?);
        allouer(&device, &allocator)?;

        let memoires = allocator.heap_budgets();
        assert_eq!(memoires.len(), nombre_memoires);
        for (index, memoire) in memoires.iter().enumerate() {
            println!("mémoire {index} : {} Mio utilisés sur {}", memoire.usage >> 20, memoire.budget >> 20);
            assert!(memoire.budget > 0);
            assert_eq!(memoire.statistics.allocation_count, 0, "tout a été rendu");
        }
    }

    drop(device);
    drop(debugger);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

fn allouer(device: &Device, allocator: &Arc<RawAllocator>) -> Result<(), VkError> {
    let visible = VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;

    // On dit à quoi sert le buffer et qui y accède : VMA choisit la mémoire. Le résultat dépend du GPU.
    let (sommets, copie) = (VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    for (usage, acces) in [(sommets, MemoryAccess::Gpu), (sommets, MemoryAccess::CpuWrite), (copie, MemoryAccess::CpuWrite), (copie, MemoryAccess::CpuRead)] {
        let (_buffer, allocation) = RawBuffer::with_allocator(allocator, &RawBufferDescription::new(100, usage, acces))?;
        println!("{usage:?}, {acces:?} : {:?}", allocation.memory_properties());
        assert_eq!(allocation.memory_access(), acces);
        assert!(allocation.size() >= 100);

        if acces == MemoryAccess::Gpu {
            // Même si cette mémoire est aussi visible par le CPU, comme souvent sur un GPU intégré.
            assert!(matches!(allocation.map(), Err(VkError::AllocationReservedToGpu)));
            continue;
        }
        assert!(allocation.memory_properties().contains(visible));

        // Un deuxième `map` renvoie la même adresse.
        let adresse = allocation.map()?;
        assert_eq!(allocation.map()?, adresse);
        // SAFETY: `map` rend accessibles les 100 octets du buffer, dont personne d'autre ne se sert.
        unsafe { adresse.cast::<u8>().write_bytes(7, 100) };
        assert_eq!(unsafe { *adresse.cast::<u8>().add(99) }, 7);
    }

    // Les images aussi. Sans `memory_access`, seul le GPU y accède.
    let description = RawImageDescription {
        format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
        extent: VkExtent3D::from(VkExtent2D::new(64, 64)),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
        ..Default::default()
    };
    let (mut image, allocation) = RawImage::with_allocator(allocator, &description)?;
    assert!(matches!(allocation.map(), Err(VkError::AllocationReservedToGpu)));
    assert_eq!(allocator.heap_budgets().iter().map(|memoire| memoire.statistics.allocation_count).sum::<u32>(), 1);

    // L'image a déjà sa mémoire : Vulkan interdit de lui en donner une autre.
    let memoire = Arc::new(RawDeviceMemory::new(device.raw(), &RawDeviceMemoryDescription { size: image.memory_requirements().size, memory_type_index: 0 })?);
    assert!(matches!(image.bind(&memoire, 0), Err(VkError::ImageAlreadyBound)));

    // L'ordre dans lequel on lâche la ressource et l'allocation ne compte pas : l'image garde la sienne.
    drop(allocation);
    Ok(())
}
