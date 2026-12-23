//! Les handles et les structures de VMA. Leur disposition en mémoire est comparée à celle du C++ par
//! `tests/000_disposition.rs`.

use std::ffi::{c_char, c_void};
use std::ptr;
use crate::vma_flags::{VmaAllocationCreateFlags, VmaAllocatorCreateFlags, VmaMemoryUsage};

/// Une fonction Vulkan, de n'importe quelle signature : la convertir vers sa vraie signature avant de l'appeler.
pub type PfnVkVoidFunction = Option<unsafe extern "system" fn()>;

macro_rules! handle {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub *mut c_void);

        impl $name {
            pub const fn null() -> Self {
                Self(ptr::null_mut())
            }

            pub fn is_null(self) -> bool {
                self.0.is_null()
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::null()
            }
        }
    };
}

handle!(
    /// L'allocateur : un par device.
    VmaAllocator
);
handle!(
    /// Une portion de mémoire.
    VmaAllocation
);
handle!(
    /// Une réserve à part. Ce binding n'en crée pas : toujours nul.
    VmaPool
);

/// Les fonctions Vulkan dont VMA se sert.
///
/// Les deux premières suffisent : VMA leur demande toutes les autres, laissées à `None`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VmaVulkanFunctions {
    pub vk_get_instance_proc_addr: PfnVkVoidFunction,
    pub vk_get_device_proc_addr: PfnVkVoidFunction,
    pub vk_get_physical_device_properties: PfnVkVoidFunction,
    pub vk_get_physical_device_memory_properties: PfnVkVoidFunction,
    pub vk_allocate_memory: PfnVkVoidFunction,
    pub vk_free_memory: PfnVkVoidFunction,
    pub vk_map_memory: PfnVkVoidFunction,
    pub vk_unmap_memory: PfnVkVoidFunction,
    pub vk_flush_mapped_memory_ranges: PfnVkVoidFunction,
    pub vk_invalidate_mapped_memory_ranges: PfnVkVoidFunction,
    pub vk_bind_buffer_memory: PfnVkVoidFunction,
    pub vk_bind_image_memory: PfnVkVoidFunction,
    pub vk_get_buffer_memory_requirements: PfnVkVoidFunction,
    pub vk_get_image_memory_requirements: PfnVkVoidFunction,
    pub vk_create_buffer: PfnVkVoidFunction,
    pub vk_destroy_buffer: PfnVkVoidFunction,
    pub vk_create_image: PfnVkVoidFunction,
    pub vk_destroy_image: PfnVkVoidFunction,
    pub vk_cmd_copy_buffer: PfnVkVoidFunction,
    pub vk_get_buffer_memory_requirements_2_khr: PfnVkVoidFunction,
    pub vk_get_image_memory_requirements_2_khr: PfnVkVoidFunction,
    pub vk_bind_buffer_memory_2_khr: PfnVkVoidFunction,
    pub vk_bind_image_memory_2_khr: PfnVkVoidFunction,
    pub vk_get_physical_device_memory_properties_2_khr: PfnVkVoidFunction,
    pub vk_get_device_buffer_memory_requirements: PfnVkVoidFunction,
    pub vk_get_device_image_memory_requirements: PfnVkVoidFunction,
    pub vk_get_memory_win32_handle_khr: PfnVkVoidFunction,
    pub vk_get_physical_device_properties_2_khr: PfnVkVoidFunction,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VmaAllocatorCreateInfo {
    pub flags: VmaAllocatorCreateFlags,
    /// `VkPhysicalDevice`
    pub physical_device: *mut c_void,
    /// `VkDevice`
    pub device: *mut c_void,
    /// La taille d'un bloc dans les grandes mémoires. 0 : le choix de VMA, 256 Mio.
    pub preferred_large_heap_block_size: u64,
    /// `VkAllocationCallbacks`
    pub p_allocation_callbacks: *const c_void,
    /// `VmaDeviceMemoryCallbacks`
    pub p_device_memory_callbacks: *const c_void,
    pub p_heap_size_limit: *const u64,
    pub p_vulkan_functions: *const VmaVulkanFunctions,
    /// `VkInstance`
    pub instance: *mut c_void,
    /// La version de Vulkan demandée par l'application, codée comme `VK_API_VERSION_1_3`. VMA est compilé pour 1.3 au plus.
    pub vulkan_api_version: u32,
    /// `VkExternalMemoryHandleTypeFlagsKHR`
    pub p_type_external_memory_handle_types: *const u32,
}

impl Default for VmaAllocatorCreateInfo {
    fn default() -> Self {
        Self {
            flags: VmaAllocatorCreateFlags::default(),
            physical_device: ptr::null_mut(),
            device: ptr::null_mut(),
            preferred_large_heap_block_size: 0,
            p_allocation_callbacks: ptr::null(),
            p_device_memory_callbacks: ptr::null(),
            p_heap_size_limit: ptr::null(),
            p_vulkan_functions: ptr::null(),
            instance: ptr::null_mut(),
            vulkan_api_version: 0,
            p_type_external_memory_handle_types: ptr::null(),
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VmaAllocationCreateInfo {
    pub flags: VmaAllocationCreateFlags,
    pub usage: VmaMemoryUsage,
    /// `VkMemoryPropertyFlags` : ce que la mémoire doit avoir.
    pub required_flags: u32,
    /// `VkMemoryPropertyFlags` : ce qu'il vaut mieux qu'elle ait.
    pub preferred_flags: u32,
    /// Les types de mémoire permis, un bit par type. 0 : tous.
    pub memory_type_bits: u32,
    pub pool: VmaPool,
    pub p_user_data: *mut c_void,
    pub priority: f32,
    pub min_alignment: u64,
}

impl Default for VmaAllocationCreateInfo {
    fn default() -> Self {
        Self {
            flags: VmaAllocationCreateFlags::default(),
            usage: VmaMemoryUsage::default(),
            required_flags: 0,
            preferred_flags: 0,
            memory_type_bits: 0,
            pool: VmaPool::null(),
            p_user_data: ptr::null_mut(),
            priority: 0.0,
            min_alignment: 0,
        }
    }
}

/// Où se trouve une allocation. Tout est fixe pendant sa vie, sauf `p_mapped_data`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VmaAllocationInfo {
    /// Le numéro du type de mémoire.
    pub memory_type: u32,
    /// `VkDeviceMemory`, partagée avec d'autres allocations.
    pub device_memory: u64,
    /// Le début de l'allocation dans `device_memory`, en octets.
    pub offset: u64,
    pub size: u64,
    pub p_mapped_data: *mut c_void,
    pub p_user_data: *mut c_void,
    pub p_name: *const c_char,
}

impl Default for VmaAllocationInfo {
    fn default() -> Self {
        Self {
            memory_type: 0,
            device_memory: 0,
            offset: 0,
            size: 0,
            p_mapped_data: ptr::null_mut(),
            p_user_data: ptr::null_mut(),
            p_name: ptr::null(),
        }
    }
}

/// Ce que VMA a réservé. Un bloc est une `VkDeviceMemory`, qui contient des allocations.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VmaStatistics {
    pub block_count: u32,
    pub allocation_count: u32,
    pub block_bytes: u64,
    pub allocation_bytes: u64,
}

/// L'état d'une des mémoires du GPU.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VmaBudget {
    pub statistics: VmaStatistics,
    /// Les octets utilisés par le programme, y compris hors de VMA.
    pub usage: u64,
    /// Les octets que le programme peut utiliser en tout. Au-delà, il risque des lenteurs ou des échecs.
    pub budget: u64,
}
