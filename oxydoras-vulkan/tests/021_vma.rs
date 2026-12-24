//! Exemple : confier la mémoire à VMA (Vulkan Memory Allocator) avec les wrappers, sans passer par `Buffer` et `Image` de
//! toolkit. Puis lui demander combien de mémoire il reste.

mod common;

use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use common::load_vulkan;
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
use oxydoras_vulkan::wrappers::{
    MemoryAccess, RawAllocator, RawAllocatorDescription, RawBuffer, RawBufferDescription, RawDebugger, RawDebuggerDescription, RawDeviceMemory, RawDeviceMemoryDescription, RawImage, RawImageDescription, RawInstance, RawInstanceDescription,
};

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
fn lets_vma_manage_the_memory() -> Result<(), VkError> {
    let vulkan = load_vulkan();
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
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = RawDebugger::new(&instance, &unsafe { RawDebuggerDescription::new(receive) })?;

    let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
    let family = physical_device.raw_physical_device().queue_families().iter().position(|family| family.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
    let heap_count = physical_device.raw_physical_device().memory_properties().memory_heap_count as usize;

    // Avec cette extension, le pilote dit lui-même ce qu'il reste de mémoire. Sans elle, VMA l'estime.
    let use_memory_budget = physical_device.supports_extension(EXT_MEMORY_BUDGET_NAME);
    let extensions = if use_memory_budget { vec![VkName::new(EXT_MEMORY_BUDGET_NAME)] } else { vec![] };
    let description = DeviceDescription {
        graphic_queue_family: family,
        transfer_queue_family: family,
        compute_queue_family: family,
        present_queue_family: family,
        extensions: &extensions,
        ..Default::default()
    };
    let device = Device::new(physical_device, &description)?;

    // `Device` a déjà le sien, `device.raw_allocator()`. On en crée un autre pour l'exemple.
    for use_memory_budget in [false, use_memory_budget] {
        let allocator = Arc::new(RawAllocator::new(device.raw(), &RawAllocatorDescription { use_memory_budget })?);
        allocate(&device, &allocator)?;

        let memories = allocator.heap_budgets();
        assert_eq!(memories.len(), heap_count);
        for (index, memory) in memories.iter().enumerate() {
            println!("mémoire {index} : {} Mio utilisés sur {}", memory.usage >> 20, memory.budget >> 20);
            assert!(memory.budget > 0);
            assert_eq!(memory.statistics.allocation_count, 0, "tout a été rendu");
        }
    }

    drop(device);
    drop(debugger);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

fn allocate(device: &Device, allocator: &Arc<RawAllocator>) -> Result<(), VkError> {
    let visible = VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;

    // On dit à quoi sert le buffer et qui y accède : VMA choisit la mémoire. Le résultat dépend du GPU.
    let (vertices, copy) = (VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    for (usage, access) in [(vertices, MemoryAccess::Gpu), (vertices, MemoryAccess::CpuWrite), (copy, MemoryAccess::CpuWrite), (copy, MemoryAccess::CpuRead)] {
        let (_buffer, allocation) = RawBuffer::with_allocator(allocator, &RawBufferDescription::new(100, usage), access)?;
        println!("{usage:?}, {access:?} : {:?}", allocation.memory_properties());
        assert_eq!(allocation.memory_access(), access);
        assert!(allocation.size() >= 100);

        if access == MemoryAccess::Gpu {
            // Même si cette mémoire est aussi visible par le CPU, comme souvent sur un GPU intégré.
            assert!(matches!(allocation.map(), Err(VkError::AllocationReservedToGpu)));
            continue;
        }
        assert!(allocation.memory_properties().contains(visible));

        // Un deuxième `map` renvoie la même adresse.
        let address = allocation.map()?;
        assert_eq!(allocation.map()?, address);
        // SAFETY: `map` rend accessibles les 100 octets du buffer, dont personne d'autre ne se sert.
        unsafe { address.cast::<u8>().write_bytes(7, 100) };
        assert_eq!(unsafe { *address.cast::<u8>().add(99) }, 7);
    }

    // Les images aussi. Ici, seul le GPU y accède.
    let description = RawImageDescription {
        format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
        extent: VkExtent3D::from(VkExtent2D::new(64, 64)),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
        ..Default::default()
    };
    let (mut image, allocation) = RawImage::with_allocator(allocator, &description, MemoryAccess::Gpu)?;
    assert!(matches!(allocation.map(), Err(VkError::AllocationReservedToGpu)));
    assert_eq!(allocator.heap_budgets().iter().map(|memory| memory.statistics.allocation_count).sum::<u32>(), 1);

    // L'image a déjà sa mémoire : Vulkan interdit de lui en donner une autre.
    let memory = Arc::new(RawDeviceMemory::new(device.raw(), &RawDeviceMemoryDescription { size: image.memory_requirements().size, memory_type_index: 0 })?);
    assert!(matches!(image.bind(&memory, 0), Err(VkError::ImageAlreadyBound)));

    // L'ordre dans lequel on lâche la ressource et l'allocation ne compte pas : l'image garde la sienne.
    drop(allocation);
    Ok(())
}
