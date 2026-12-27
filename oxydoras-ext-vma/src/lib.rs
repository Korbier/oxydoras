//! Binding écrit à la main de [Vulkan Memory Allocator][vma] (VMA) 3.5.0, la bibliothèque C++ d'AMD qui gère la mémoire du GPU.
//!
//! Il ne contient que les fonctions dont Oxydoras a besoin, et garde les noms de VMA. La référence reste donc la
//! [documentation de VMA][doc].
//!
//! # Avec n'importe quel binding Vulkan
//!
//! Ce crate ne dépend d'aucun binding Vulkan. Il utilise des types bruts :
//!
//! | Vulkan | Ici |
//! | --- | --- |
//! | `VkInstance`, `VkPhysicalDevice`, `VkDevice` | `*mut c_void` |
//! | `VkBuffer`, `VkImage`, `VkDeviceMemory` | `u64` |
//! | `VkResult` | `i32`, 0 pour un succès |
//! | Les flags, comme `VkMemoryPropertyFlags` | `u32` |
//! | Les fonctions | [`PfnVkVoidFunction`](vma_types::PfnVkVoidFunction) |
//!
//! VMA n'est lié à aucune bibliothèque Vulkan non plus. On lui donne `vkGetInstanceProcAddr` et `vkGetDeviceProcAddr` dans
//! [`VmaVulkanFunctions`](vma_types::VmaVulkanFunctions), et il demande les autres fonctions tout seul.
//!
//! # Exemple
//!
//! ```no_run
//! use std::ffi::c_void;
//! use oxydoras_ext_vma::vma_flags::{VmaAllocationCreateFlags, VmaMemoryUsage};
//! use oxydoras_ext_vma::vma_functions::{vmaCreateAllocator, vmaCreateBuffer, vmaDestroyAllocator, vmaFreeMemory};
//! use oxydoras_ext_vma::vma_types::{PfnVkVoidFunction, VmaAllocation, VmaAllocationCreateInfo, VmaAllocationInfo, VmaAllocator, VmaAllocatorCreateInfo, VmaVulkanFunctions};
//!
//! /// Crée un buffer que le CPU remplit. `buffer_create_info` est un `VkBufferCreateInfo`.
//! ///
//! /// # Safety
//! /// Les handles et les pointeurs sont valides et vont ensemble, et le device est en version 1.3 au moins.
//! unsafe fn exemple(instance: *mut c_void, physical_device: *mut c_void, device: *mut c_void, get_instance_proc_addr: PfnVkVoidFunction, get_device_proc_addr: PfnVkVoidFunction, buffer_create_info: *const c_void) {
//!     let functions = VmaVulkanFunctions { vk_get_instance_proc_addr: get_instance_proc_addr, vk_get_device_proc_addr: get_device_proc_addr, ..Default::default() };
//!     let create_info = VmaAllocatorCreateInfo { instance, physical_device, device, p_vulkan_functions: &functions, vulkan_api_version: (1 << 22) | (3 << 12), ..Default::default() };
//!     let mut allocator = VmaAllocator::null();
//!     assert_eq!(unsafe { vmaCreateAllocator(&create_info, &mut allocator) }, 0);
//!
//!     let create_info = VmaAllocationCreateInfo { usage: VmaMemoryUsage::VMA_MEMORY_USAGE_AUTO, flags: VmaAllocationCreateFlags::VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT, ..Default::default() };
//!     let (mut buffer, mut allocation, mut info) = (0, VmaAllocation::null(), VmaAllocationInfo::default());
//!     assert_eq!(unsafe { vmaCreateBuffer(allocator, buffer_create_info, &create_info, &mut buffer, &mut allocation, &mut info) }, 0);
//!
//!     // ... se servir du buffer, puis le détruire avec vkDestroyBuffer. Ensuite seulement :
//!     unsafe { vmaFreeMemory(allocator, allocation) };
//!     unsafe { vmaDestroyAllocator(allocator) };
//! }
//! ```
//!
//! Pour un exemple complet et en RAII, voir `wrappers/memory/allocator.rs` et `wrappers/memory/allocation.rs` dans `oxydoras-ext-vulkan`.
//!
//! [vma]: https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator
//! [doc]: https://gpuopen-librariesandsdks.github.io/VulkanMemoryAllocator/html/

pub mod vma_flags;
pub mod vma_functions;
pub mod vma_types;
