use crate::binding::constants::limits;
use crate::binding::vk_vulkan_1_0::vk_types::{VkMemoryHeap, VkMemoryType};

#[repr(C)]
#[derive(Clone, Debug, Default)]
pub struct VkPhysicalDeviceMemoryProperties {
    pub memory_type_count: u32,
    pub memory_types: [VkMemoryType; limits::VK_MAX_MEMORY_TYPES],
    pub memory_heap_count: u32,
    pub memory_heaps: [VkMemoryHeap; limits::VK_MAX_MEMORY_HEAPS],
}
