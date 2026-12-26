use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

pub struct IndirectBatch {
    pub vertex_buffer: VkNonDispatchableHandle,
    pub index_buffer: VkNonDispatchableHandle,
    pub first_command: usize,
    pub draw_count: u32,
}
