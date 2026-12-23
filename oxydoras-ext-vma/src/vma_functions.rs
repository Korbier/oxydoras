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

    /// Réserve la mémoire dont `buffer` (`VkBuffer`) a besoin, sans la lui associer. `p_allocation_info` peut être nul.
    pub fn vmaAllocateMemoryForBuffer(allocator: VmaAllocator, buffer: u64, p_create_info: *const VmaAllocationCreateInfo, p_allocation: *mut VmaAllocation, p_allocation_info: *mut VmaAllocationInfo) -> i32;

    /// Réserve la mémoire dont `image` (`VkImage`) a besoin, sans la lui associer. `p_allocation_info` peut être nul.
    pub fn vmaAllocateMemoryForImage(allocator: VmaAllocator, image: u64, p_create_info: *const VmaAllocationCreateInfo, p_allocation: *mut VmaAllocation, p_allocation_info: *mut VmaAllocationInfo) -> i32;

    pub fn vmaFreeMemory(allocator: VmaAllocator, allocation: VmaAllocation);

    /// Associe la mémoire à `buffer` (`VkBuffer`).
    pub fn vmaBindBufferMemory(allocator: VmaAllocator, allocation: VmaAllocation, buffer: u64) -> i32;

    /// Associe la mémoire à `image` (`VkImage`).
    pub fn vmaBindImageMemory(allocator: VmaAllocator, allocation: VmaAllocation, image: u64) -> i32;

    /// Donne l'adresse de l'allocation pour le CPU. Sa mémoire doit être `HOST_VISIBLE`.
    pub fn vmaMapMemory(allocator: VmaAllocator, allocation: VmaAllocation, pp_data: *mut *mut c_void) -> i32;

    /// L'adresse donnée par `vmaMapMemory` ne doit plus servir.
    pub fn vmaUnmapMemory(allocator: VmaAllocator, allocation: VmaAllocation);
}
