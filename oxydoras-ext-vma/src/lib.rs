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
//! use std::ptr;
//! use oxydoras_ext_vma::vma_flags::VmaAllocatorCreateFlags;
//! use oxydoras_ext_vma::vma_functions::{vmaAllocateMemoryForBuffer, vmaBindBufferMemory, vmaCreateAllocator, vmaDestroyAllocator, vmaFreeMemory};
//! use oxydoras_ext_vma::vma_types::{PfnVkVoidFunction, VmaAllocation, VmaAllocationCreateInfo, VmaAllocationInfo, VmaAllocator, VmaAllocatorCreateInfo, VmaVulkanFunctions};
//!
//! /// Donne de la mémoire `HOST_VISIBLE` et `HOST_COHERENT` à un buffer déjà créé.
//! ///
//! /// # Safety
//! /// Les handles sont valides et vont ensemble, et le device est en version 1.3 au moins.
//! unsafe fn exemple(instance: *mut c_void, physical_device: *mut c_void, device: *mut c_void, get_instance_proc_addr: PfnVkVoidFunction, get_device_proc_addr: PfnVkVoidFunction, buffer: u64) {
//!     let functions = VmaVulkanFunctions { vk_get_instance_proc_addr: get_instance_proc_addr, vk_get_device_proc_addr: get_device_proc_addr, ..Default::default() };
//!     let create_info = VmaAllocatorCreateInfo { flags: VmaAllocatorCreateFlags::empty(), instance, physical_device, device, p_vulkan_functions: &functions, vulkan_api_version: (1 << 22) | (3 << 12), ..Default::default() };
//!     let mut allocator = VmaAllocator::null();
//!     assert_eq!(unsafe { vmaCreateAllocator(&create_info, &mut allocator) }, 0);
//!
//!     let create_info = VmaAllocationCreateInfo { required_flags: 0x2 | 0x4, ..Default::default() };
//!     let (mut allocation, mut info) = (VmaAllocation::null(), VmaAllocationInfo::default());
//!     assert_eq!(unsafe { vmaAllocateMemoryForBuffer(allocator, buffer, &create_info, &mut allocation, &mut info) }, 0);
//!     assert_eq!(unsafe { vmaBindBufferMemory(allocator, allocation, buffer) }, 0);
//!
//!     // ... se servir du buffer, puis le détruire avec vkDestroyBuffer. Ensuite seulement :
//!     unsafe { vmaFreeMemory(allocator, allocation) };
//!     unsafe { vmaDestroyAllocator(allocator) };
//! }
//! ```
//!
//! Pour un exemple complet et en RAII, voir `wrappers/allocator.rs` et `wrappers/allocation.rs` dans `oxydoras-vulkan`.
//!
//! [vma]: https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator
//! [doc]: https://gpuopen-librariesandsdks.github.io/VulkanMemoryAllocator/html/

pub mod vma_flags;
pub mod vma_functions;
pub mod vma_types;
