//! Les fonctions de VMA.
//!
//! Toutes sont `unsafe`, car VMA ne vérifie pas ce qu'on lui donne :
//!
//! - les pointeurs et les handles sont valides, et viennent du même allocateur et du même device ;
//! - chaque allocation est libérée une seule fois, après sa ressource et avant l'allocateur ;
//! - `vmaMapMemory` et `vmaUnmapMemory` vont par deux.
//!
//! En debug, des `assert` de VMA arrêtent le programme sur certaines de ces fautes.

use std::ffi::c_void;
use crate::vma_types::{VmaAllocation, VmaAllocationCreateInfo, VmaAllocationInfo, VmaAllocator, VmaAllocatorCreateInfo, VmaBudget};

// La bibliothèque est compilée et liée par build.rs.
#[allow(non_snake_case)]
unsafe extern "C" {
    /// Les données de `p_create_info` ne servent que pendant l'appel.
    pub fn vmaCreateAllocator(p_create_info: *const VmaAllocatorCreateInfo, p_allocator: *mut VmaAllocator) -> i32;

    pub fn vmaDestroyAllocator(allocator: VmaAllocator);

    /// Signale une nouvelle image. VMA redemande alors la mémoire disponible au pilote.
    pub fn vmaSetCurrentFrameIndex(allocator: VmaAllocator, frame_index: u32);

    /// Écrit un `VmaBudget` par mémoire du GPU (`VkPhysicalDeviceMemoryProperties::memoryHeapCount`), 16 au plus.
    pub fn vmaGetHeapBudgets(allocator: VmaAllocator, p_budgets: *mut VmaBudget);

    /// Crée un buffer, réserve sa mémoire et la lui associe. `p_buffer_create_info` est un `VkBufferCreateInfo`, et `p_buffer`
    /// reçoit un `VkBuffer`. `p_allocation_info` peut être nul.
    pub fn vmaCreateBuffer(
        allocator: VmaAllocator,
        p_buffer_create_info: *const c_void,
        p_allocation_create_info: *const VmaAllocationCreateInfo,
        p_buffer: *mut u64,
        p_allocation: *mut VmaAllocation,
        p_allocation_info: *mut VmaAllocationInfo,
    ) -> i32;

    /// Crée une image, réserve sa mémoire et la lui associe. `p_image_create_info` est un `VkImageCreateInfo`, et `p_image`
    /// reçoit un `VkImage`. `p_allocation_info` peut être nul.
    pub fn vmaCreateImage(
        allocator: VmaAllocator,
        p_image_create_info: *const c_void,
        p_allocation_create_info: *const VmaAllocationCreateInfo,
        p_image: *mut u64,
        p_allocation: *mut VmaAllocation,
        p_allocation_info: *mut VmaAllocationInfo,
    ) -> i32;

    /// Rend la mémoire, sans détruire la ressource : appeler `vkDestroyBuffer` ou `vkDestroyImage` avant.
    pub fn vmaFreeMemory(allocator: VmaAllocator, allocation: VmaAllocation);

    /// Donne l'adresse de l'allocation pour le CPU. Elle a été créée avec un flag `HOST_ACCESS`.
    pub fn vmaMapMemory(allocator: VmaAllocator, allocation: VmaAllocation, pp_data: *mut *mut c_void) -> i32;

    /// L'adresse donnée par `vmaMapMemory` ne doit plus servir.
    pub fn vmaUnmapMemory(allocator: VmaAllocator, allocation: VmaAllocation);
}
