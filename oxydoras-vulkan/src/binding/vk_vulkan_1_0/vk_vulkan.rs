use std::ffi::{CStr, c_char, c_void};
use std::ptr;
use crate::binding::vk_allocator::AllocationCallbacks;
use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_buffer_create_info::VkBufferCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use crate::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkImageLayout, VkIndexType, VkPipelineBindPoint, VkResult, VkSubpassContents};
use crate::binding::vk_vulkan_1_0::vk_copy_descriptor_set::VkCopyDescriptorSet;
use crate::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_extension_properties::ExtensionProperties;
use crate::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkCommandBufferResetFlags, VkDependencyFlags, VkDescriptorPoolResetFlags, VkMemoryMapFlags, VkPipelineStageFlags, VkQueryResultFlags, VkShaderStageFlags};
use crate::binding::vk_vulkan_1_0::vk_frame_buffer_create_info::VkFramebufferCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageViewCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_layer_properties::VkLayerProperties;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;
use crate::binding::vk_vulkan_1_0::vk_pipeline_layout_create_info::VkPipelineLayoutCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_queue_family_properties::VkQueueFamilyProperties;
use crate::binding::vk_vulkan_1_0::vk_render_pass_create_info::VkRenderPassCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_shader_module_create_info::VkShaderModuleCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_graphics_pipeline_create_info::VkGraphicsPipelineCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_image_create_info::VkImageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_memory_barrier::VkMemoryBarrier;
use crate::binding::vk_vulkan_1_0::vk_physical_device_memory_properties::VkPhysicalDeviceMemoryProperties;
use crate::binding::vk_vulkan_1_0::vk_query_pool_create_info::VkQueryPoolCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_render_pass_begin_info::VkRenderPassBeginInfo;
use crate::binding::vk_vulkan_1_0::vk_sampler_create_info::VkSamplerCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_semaphore_create_info::VkSemaphoreCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkBufferCopy, VkBufferImageCopy, VkDeviceSize, VkMemoryRequirements, VkRect2D, VkViewport};
use crate::binding::vk_vulkan_1_0::vk_write_descriptor_set::VkWriteDescriptorSet;
use crate::binding::{two_step_call, two_step_call_void, VkVoidResult};

/// Fonctions globales, d'instance et de physical device, prises dans le loader.
///
/// `vk_destroy_device` reste ici, à côté de `vk_create_device` : un device doit pouvoir être détruit même si
/// le chargement de ses fonctions a échoué.
#[derive(Debug)]
pub struct VkVulkan {
    vk_get_instance_proc_addr: VkGetInstanceProcAddr,
    vk_get_device_proc_addr: VkGetDeviceProcAddr,
    vk_enumerate_instance_extension_properties: VkEnumerateInstanceExtensionProperties,
    vk_enumerate_instance_layer_properties: VkEnumerateInstanceLayerProperties,
    vk_create_instance: VkCreateInstance,
    vk_destroy_instance: VkDestroyInstance,
    vk_enumerate_physical_devices: VkEnumeratePhysicalDevices,
    vk_get_physical_device_properties: VkGetPhysicalDeviceProperties,
    vk_get_physical_device_features: VkGetPhysicalDeviceFeatures,
    vk_get_physical_device_queue_family_properties: VkGetPhysicalDeviceQueueFamilyProperties,
    vk_create_device: VkCreateDevice,
    vk_destroy_device: VkDestroyDevice,
    vk_enumerate_device_extension_properties: VkEnumerateDeviceExtensionProperties,
    vk_get_physical_device_memory_properties: VkGetPhysicalDeviceMemoryProperties,
}

/// Fonctions qui agissent sur un device, une queue ou un command buffer, demandées au device lui-même.
#[derive(Debug)]
pub struct VkVulkanDevice {
    vk_get_device_queue: VkGetDeviceQueue,
    vk_create_image: VkCreateImage,
    vk_destroy_image: VkDestroyImage,
    vk_create_image_view: VkCreateImageView,
    vk_destroy_image_view: VkDestroyImageView,
    vk_create_shader_module: VkCreateShaderModule,
    vk_destroy_shader_module: VkDestroyShaderModule,
    vk_create_pipeline_layout: VkCreatePipelineLayout,
    vk_destroy_pipeline_layout: VkDestroyPipelineLayout,
    vk_create_render_pass: VkCreateRenderPass,
    vk_destroy_render_pass: VkDestroyRenderPass,
    vk_create_graphics_pipelines: VkCreateGraphicsPipelines,
    vk_destroy_pipeline: VkDestroyPipeline,
    vk_create_framebuffer: VkCreateFramebuffer,
    vk_destroy_framebuffer: VkDestroyFramebuffer,
    vk_create_command_pool: VkCreateCommandPool,
    vk_destroy_command_pool: VkDestroyCommandPool,
    vk_allocate_command_buffers: VkAllocateCommandBuffers,
    vk_begin_command_buffer: VkBeginCommandBuffer,
    vk_cmd_begin_render_pass: VkCmdBeginRenderPass,
    vk_cmd_bind_pipeline: VkCmdBindPipeline,
    vk_cmd_set_viewport: VkCmdSetViewport,
    vk_cmd_set_scissor: VkCmdSetScissor,
    vk_cmd_draw: VkCmdDraw,
    vk_cmd_end_render_pass: VkCmdEndRenderPass,
    vk_end_command_buffer: VkEndCommandBuffer,
    vk_create_semaphore: VkCreateSemaphore,
    vk_destroy_semaphore: VkDestroySemaphore,
    vk_queue_submit: VkQueueSubmit,
    vk_device_wait_idle: VkDeviceWaitIdle,
    vk_queue_wait_idle: VkQueueWaitIdle,
    vk_reset_command_buffer: VkResetCommandBuffer,
    vk_create_fence: VkCreateFence,
    vk_destroy_fence: VkDestroyFence,
    vk_wait_for_fences: VkWaitForFences,
    vk_reset_fences: VkResetFences,
    vk_create_buffer: VkCreateBuffer,
    vk_destroy_buffer: VkDestroyBuffer,
    vk_get_buffer_memory_requirements: VkGetBufferMemoryRequirements,
    vk_allocate_memory: VkAllocateMemory,
    vk_free_memory: VkFreeMemory,
    vk_bind_buffer_memory: VkBindBufferMemory,
    vk_bind_image_memory: VkBindImageMemory,
    vk_map_memory: VkMapMemory,
    vk_unmap_memory: VkUnmapMemory,
    vk_cmd_bind_vertex_buffer: VkCmdBindVertexBuffer,
    vk_cmd_copy_buffer: VkCmdCopyBuffer,
    vk_cmd_copy_buffer_to_image: VkCmdCopyBufferToImage,
    vk_cmd_bind_index_buffer: VkCmdBindIndexBuffer,
    vk_cmd_draw_indexed: VkCmdDrawIndexed,
    vk_cmd_draw_indexed_indirect: VkCmdDrawIndexedIndirect,
    vk_create_descriptor_set_layout: VkCreateDescriptorSetLayout,
    vk_destroy_descriptor_set_layout: VkDestroyDescriptorSetLayout,
    vk_create_descriptor_pool: VkCreateDescriptorPool,
    vk_reset_descriptor_pool: VkResetDescriptorPool,
    vk_destroy_descriptor_pool: VkDestroyDescriptorPool,
    vk_allocate_descriptor_sets: VkAllocateDescriptorSets,
    vk_free_descriptor_sets: VkFreeDescriptorSets,
    vk_update_descriptor_sets: VkUpdateDescriptorSets,
    vk_cmd_bind_descriptor_sets: VkCmdBindDescriptorSets,
    vk_get_image_memory_requirements: VkGetImageMemoryRequirements,
    vk_cmd_pipeline_barrier: VkCmdPipelineBarrier,
    vk_create_sampler: VkCreateSampler,
    vk_destroy_sampler: VkDestroySampler,
    vk_cmd_push_constants: VkCmdPushConstants,
    vk_create_query_pool: VkCreateQueryPool,
    vk_destroy_query_pool: VkDestroyQueryPool,
    vk_get_query_pool_results: VkGetQueryPoolResults,
    vk_cmd_reset_query_pool: VkCmdResetQueryPool,
}

impl VkVulkan {
    pub(crate) fn new(vk_library: &VkLibrary) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_get_instance_proc_addr: unsafe { vk_library.get(c"vkGetInstanceProcAddr")? },
            vk_get_device_proc_addr: unsafe { vk_library.get(c"vkGetDeviceProcAddr")? },
            vk_enumerate_instance_extension_properties: unsafe { vk_library.get(c"vkEnumerateInstanceExtensionProperties")? },
            vk_enumerate_instance_layer_properties: unsafe { vk_library.get(c"vkEnumerateInstanceLayerProperties")? },
            vk_create_instance: unsafe { vk_library.get(c"vkCreateInstance")? },
            vk_destroy_instance: unsafe { vk_library.get(c"vkDestroyInstance")? },
            vk_enumerate_physical_devices: unsafe { vk_library.get(c"vkEnumeratePhysicalDevices")? },
            vk_get_physical_device_properties: unsafe { vk_library.get(c"vkGetPhysicalDeviceProperties")? },
            vk_get_physical_device_features: unsafe { vk_library.get(c"vkGetPhysicalDeviceFeatures")? },
            vk_get_physical_device_queue_family_properties: unsafe { vk_library.get(c"vkGetPhysicalDeviceQueueFamilyProperties")? },
            vk_create_device: unsafe { vk_library.get(c"vkCreateDevice")? },
            vk_destroy_device: unsafe { vk_library.get(c"vkDestroyDevice")? },
            vk_enumerate_device_extension_properties: unsafe { vk_library.get(c"vkEnumerateDeviceExtensionProperties")? },
            vk_get_physical_device_memory_properties: unsafe { vk_library.get(c"vkGetPhysicalDeviceMemoryProperties")? },
        })
    }
}

impl VkVulkanDevice {
    pub(crate) fn new(vulkan: &VkVulkan, device: &VkHandle) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_get_device_queue: unsafe { vulkan.vk_get_device_proc(device, c"vkGetDeviceQueue")? },
            vk_create_image: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateImage")? },
            vk_destroy_image: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyImage")? },
            vk_create_image_view: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateImageView")? },
            vk_destroy_image_view: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyImageView")? },
            vk_create_shader_module: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateShaderModule")? },
            vk_destroy_shader_module: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyShaderModule")? },
            vk_create_pipeline_layout: unsafe { vulkan.vk_get_device_proc(device, c"vkCreatePipelineLayout")? },
            vk_destroy_pipeline_layout: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyPipelineLayout")? },
            vk_create_render_pass: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateRenderPass")? },
            vk_destroy_render_pass: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyRenderPass")? },
            vk_create_graphics_pipelines: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateGraphicsPipelines")? },
            vk_destroy_pipeline: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyPipeline")? },
            vk_create_framebuffer: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateFramebuffer")? },
            vk_destroy_framebuffer: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyFramebuffer")? },
            vk_create_command_pool: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateCommandPool")? },
            vk_destroy_command_pool: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyCommandPool")? },
            vk_allocate_command_buffers: unsafe { vulkan.vk_get_device_proc(device, c"vkAllocateCommandBuffers")? },
            vk_begin_command_buffer: unsafe { vulkan.vk_get_device_proc(device, c"vkBeginCommandBuffer")? },
            vk_cmd_begin_render_pass: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdBeginRenderPass")? },
            vk_cmd_bind_pipeline: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdBindPipeline")? },
            vk_cmd_set_viewport: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdSetViewport")? },
            vk_cmd_set_scissor: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdSetScissor")? },
            vk_cmd_draw: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdDraw")? },
            vk_cmd_end_render_pass: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdEndRenderPass")? },
            vk_end_command_buffer: unsafe { vulkan.vk_get_device_proc(device, c"vkEndCommandBuffer")? },
            vk_create_semaphore: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateSemaphore")? },
            vk_destroy_semaphore: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroySemaphore")? },
            vk_queue_submit: unsafe { vulkan.vk_get_device_proc(device, c"vkQueueSubmit")? },
            vk_device_wait_idle: unsafe { vulkan.vk_get_device_proc(device, c"vkDeviceWaitIdle")? },
            vk_queue_wait_idle: unsafe { vulkan.vk_get_device_proc(device, c"vkQueueWaitIdle")? },
            vk_reset_command_buffer: unsafe { vulkan.vk_get_device_proc(device, c"vkResetCommandBuffer")? },
            vk_create_fence: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateFence")? },
            vk_destroy_fence: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyFence")? },
            vk_wait_for_fences: unsafe { vulkan.vk_get_device_proc(device, c"vkWaitForFences")? },
            vk_reset_fences: unsafe { vulkan.vk_get_device_proc(device, c"vkResetFences")? },
            vk_create_buffer: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateBuffer")? },
            vk_destroy_buffer: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyBuffer")? },
            vk_get_buffer_memory_requirements: unsafe { vulkan.vk_get_device_proc(device, c"vkGetBufferMemoryRequirements")? },
            vk_allocate_memory: unsafe { vulkan.vk_get_device_proc(device, c"vkAllocateMemory")? },
            vk_free_memory: unsafe { vulkan.vk_get_device_proc(device, c"vkFreeMemory")? },
            vk_bind_buffer_memory: unsafe { vulkan.vk_get_device_proc(device, c"vkBindBufferMemory")? },
            vk_bind_image_memory: unsafe { vulkan.vk_get_device_proc(device, c"vkBindImageMemory")? },
            vk_map_memory: unsafe { vulkan.vk_get_device_proc(device, c"vkMapMemory")? },
            vk_unmap_memory: unsafe { vulkan.vk_get_device_proc(device, c"vkUnmapMemory")? },
            vk_cmd_bind_vertex_buffer: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdBindVertexBuffers")? },
            vk_cmd_copy_buffer: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdCopyBuffer")? },
            vk_cmd_copy_buffer_to_image: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdCopyBufferToImage")? },
            vk_cmd_bind_index_buffer: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdBindIndexBuffer")? },
            vk_cmd_draw_indexed: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdDrawIndexed")? },
            vk_cmd_draw_indexed_indirect: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdDrawIndexedIndirect")? },
            vk_create_descriptor_set_layout: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateDescriptorSetLayout")? },
            vk_destroy_descriptor_set_layout: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyDescriptorSetLayout")? },
            vk_create_descriptor_pool: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateDescriptorPool")? },
            vk_reset_descriptor_pool: unsafe { vulkan.vk_get_device_proc(device, c"vkResetDescriptorPool")? },
            vk_destroy_descriptor_pool: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyDescriptorPool")? },
            vk_allocate_descriptor_sets: unsafe { vulkan.vk_get_device_proc(device, c"vkAllocateDescriptorSets")? },
            vk_free_descriptor_sets: unsafe { vulkan.vk_get_device_proc(device, c"vkFreeDescriptorSets")? },
            vk_update_descriptor_sets: unsafe { vulkan.vk_get_device_proc(device, c"vkUpdateDescriptorSets")? },
            vk_cmd_bind_descriptor_sets: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdBindDescriptorSets")? },
            vk_get_image_memory_requirements: unsafe { vulkan.vk_get_device_proc(device, c"vkGetImageMemoryRequirements")? },
            vk_cmd_pipeline_barrier: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdPipelineBarrier")? },
            vk_create_sampler: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateSampler")? },
            vk_destroy_sampler: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroySampler")? },
            vk_cmd_push_constants: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdPushConstants")? },
            vk_create_query_pool: unsafe { vulkan.vk_get_device_proc(device, c"vkCreateQueryPool")? },
            vk_destroy_query_pool: unsafe { vulkan.vk_get_device_proc(device, c"vkDestroyQueryPool")? },
            vk_get_query_pool_results: unsafe { vulkan.vk_get_device_proc(device, c"vkGetQueryPoolResults")? },
            vk_cmd_reset_query_pool: unsafe { vulkan.vk_get_device_proc(device, c"vkCmdResetQueryPool")? },
        })
    }
}

type VkGetInstanceProcAddr =
    unsafe extern "system" fn(instance: *const u8, p_name: *const c_char) -> VkVoidResult;

type VkGetDeviceProcAddr =
    unsafe extern "system" fn(device: *const u8, p_name: *const c_char) -> VkVoidResult;

pub type VkEnumerateInstanceExtensionProperties = unsafe extern "system" fn(
    p_layer_name: *const c_char,
    p_property_count: *mut u32,
    p_properties: *mut ExtensionProperties,
) -> VkResult;

pub type VkEnumerateInstanceLayerProperties = unsafe extern "system" fn(
    p_property_count: *mut u32,
    p_properties: *mut VkLayerProperties,
) -> VkResult;

type VkCreateInstance = unsafe extern "system" fn(
    p_create_info: *const VkInstanceCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_instance: *mut VkHandle,
) -> VkResult;

pub type VkDestroyInstance = unsafe extern "system" fn(
    instance: *const u8,
    p_allocator: *const AllocationCallbacks,
);

type VkEnumeratePhysicalDevices = unsafe extern "system" fn(
    instance: *const u8,
    p_physical_device_count: *mut u32,
    p_physical_devices: *mut VkHandle,
) -> VkResult;

type VkGetPhysicalDeviceProperties = unsafe extern "system" fn(
    physical_device: *const u8,
    p_properties: *mut VkPhysicalDeviceProperties,
) -> VkVoidResult;

type VkGetPhysicalDeviceFeatures = unsafe extern "system" fn(
    physical_device: *const u8,
    p_properties: *mut VkPhysicalDeviceFeatures,
) -> VkVoidResult;

type VkGetPhysicalDeviceQueueFamilyProperties = unsafe extern "system" fn(
    physical_device: *const u8,
    p_queue_family_property_count: *mut u32,
    p_queue_family_properties: *mut VkQueueFamilyProperties,
) -> VkVoidResult;

type VkCreateDevice = unsafe extern "system" fn(
    physical_device: *const u8,
    p_create_info: *const VkDeviceCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_device: *mut VkHandle,
) -> VkResult;

type VkDestroyDevice = unsafe extern "system" fn(
    device: *const u8,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkGetDeviceQueue = unsafe extern "system" fn(
    device: *const u8,
    queue_family_index: u32,
    queue_index: u32,
    p_queue: *mut VkHandle,
) -> VkVoidResult;

type VkEnumerateDeviceExtensionProperties = unsafe extern "system" fn(
    physical_device: *const u8,
    p_layer_name: *const c_char,
    p_property_count: *mut u32,
    p_properties: *mut ExtensionProperties,
) -> VkResult;

type VkCreateImage = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkImageCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_image: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyImage = unsafe extern "system" fn(
    device: *const u8,
    image: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkCreateImageView = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkImageViewCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_view: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyImageView = unsafe extern "system" fn(
    device: *const u8,
    image_view: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkCreateShaderModule = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkShaderModuleCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_shader_module: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyShaderModule = unsafe extern "system" fn(
    device: *const u8,
    shader_module: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkCreatePipelineLayout = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkPipelineLayoutCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_shader_module: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyPipelineLayout = unsafe extern "system" fn(
    device: *const u8,
    pipeline_layout: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkCreateRenderPass = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkRenderPassCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_render_pass: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyRenderPass = unsafe extern "system" fn(
    device: *const u8,
    render_pass: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkCreateGraphicsPipelines = unsafe extern "system" fn(
    device: *const u8,
    pipeline_cache: VkNonDispatchableHandle,
    create_info_count: u32,
    p_create_infos: *const VkGraphicsPipelineCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_pipelines: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyPipeline = unsafe extern "system" fn(
    device: *const u8,
    pipeline: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkCreateFramebuffer = unsafe extern "system" fn(
    device: *const u8,
    p_create_infos: *const VkFramebufferCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_framebuffer: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyFramebuffer = unsafe extern "system" fn(
    device: *const u8,
    framebuffer: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkCreateCommandPool = unsafe extern "system" fn(
    device: *const u8,
    p_create_infos: *const VkCommandPoolCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_command_pool: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyCommandPool = unsafe extern "system" fn(
    device: *const u8,
    command_pool: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkAllocateCommandBuffers = unsafe extern "system" fn(
    device: *const u8,
    p_allocate_infos: *const VkCommandBufferAllocateInfo,
    p_command_buffers: *mut VkHandle,
) -> VkResult;

type VkBeginCommandBuffer = unsafe extern "system" fn(
    command_buffer: *const u8,
    p_render_pass_begin: *const VkCommandBufferBeginInfo
) -> VkResult;

type VkCmdBeginRenderPass = unsafe extern "system" fn(
    command_buffer: *const u8,
    p_begin_info: *const VkRenderPassBeginInfo,
    contents: VkSubpassContents
);

type VkCmdBindPipeline = unsafe extern "system" fn(
    command_buffer: *const u8,
    pipeline_bind_point: VkPipelineBindPoint,
    pipeline: VkNonDispatchableHandle,
);

type VkCmdSetViewport = unsafe extern "system" fn(
    command_buffer: *const u8,
    first_viewport: u32,
    viewport_count: u32,
    p_viewports: *const VkViewport,
);

type VkCmdSetScissor = unsafe extern "system" fn(
    command_buffer: *const u8,
    first_scissor: u32,
    scissor_count: u32,
    p_scissors: *const VkRect2D,
);

type VkCmdDraw = unsafe extern "system" fn(
    command_buffer: *const u8,
    vertex_count: u32,
    instance_count: u32,
    first_vertex: u32,
    first_instance: u32,
);

type VkCmdEndRenderPass = unsafe extern "system" fn(
    command_buffer: *const u8,
);

type VkEndCommandBuffer = unsafe extern "system" fn(
    command_buffer: *const u8,
) -> VkResult;

type VkCreateSemaphore = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkSemaphoreCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_semaphore: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroySemaphore = unsafe extern "system" fn(
    device: *const u8,
    semaphore: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
) -> VkVoidResult;

type VkQueueSubmit = unsafe extern "system" fn(
    queue: *const u8,
    submit_count: u32,
    p_submits: *const VkSubmitInfo,
    fence: VkNonDispatchableHandle,
) -> VkResult;

type VkDeviceWaitIdle = unsafe extern "system" fn(
    device: *const u8,
) -> VkResult;

type VkQueueWaitIdle = unsafe extern "system" fn(
    queue: *const u8,
) -> VkResult;

type VkResetCommandBuffer = unsafe extern "system" fn(
    command_buffer: *const u8,
    flags: VkCommandBufferResetFlags,
) -> VkResult;

type VkCreateFence = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkFenceCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_fence: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyFence = unsafe extern "system" fn(
    device: *const u8,
    fence: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkWaitForFences = unsafe extern "system" fn(
    device: *const u8,
    fence_count: u32,
    fence: *const VkNonDispatchableHandle,
    wait_all: VkBool32,
    timeout: u64
) -> VkResult;

type VkResetFences = unsafe extern "system" fn(
    device: *const u8,
    fence_count: u32,
    fence: *const VkNonDispatchableHandle
) -> VkResult;

type VkCreateBuffer = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkBufferCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_buffer: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyBuffer = unsafe extern "system" fn(
    device: *const u8,
    buffer: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkGetBufferMemoryRequirements = unsafe extern "system" fn(
    device: *const u8,
    buffer: VkNonDispatchableHandle,
    p_memory_requirements: *mut VkMemoryRequirements,
) -> VkResult;

type VkGetPhysicalDeviceMemoryProperties = unsafe extern "system" fn(
    physical_device: *const u8,
    p_memory_properties: *mut VkPhysicalDeviceMemoryProperties,
);

type VkAllocateMemory = unsafe extern "system" fn(
    device: *const u8,
    p_allocate_info: *const VkMemoryAllocateInfo,
    p_allocator: *const AllocationCallbacks,
    p_memory: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkFreeMemory = unsafe extern "system" fn(
    device: *const u8,
    memory: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkBindBufferMemory = unsafe extern "system" fn(
    device: *const u8,
    buffer: VkNonDispatchableHandle,
    memory: VkNonDispatchableHandle,
    memory_offset: VkDeviceSize,
) -> VkResult;

type VkBindImageMemory = unsafe extern "system" fn(
    device: *const u8,
    image: VkNonDispatchableHandle,
    memory: VkNonDispatchableHandle,
    memory_offset: VkDeviceSize,
) -> VkResult;

type VkMapMemory = unsafe extern "system" fn(
    device: *const u8,
    memory: VkNonDispatchableHandle,
    offset: VkDeviceSize,
    size: VkDeviceSize,
    flags: VkMemoryMapFlags,
    pp_data: *mut *mut c_void,
) -> VkResult;

type VkUnmapMemory = unsafe extern "system" fn(
    device: *const u8,
    memory: VkNonDispatchableHandle
);

type VkCmdBindVertexBuffer = unsafe extern "system" fn(
    command_buffer: *const u8,
    first_binding: u32,
    binding_count: u32,
    p_buffers: *const VkNonDispatchableHandle,
    p_offsets: *const VkDeviceSize,
) -> VkResult;

type VkCmdCopyBuffer = unsafe extern "system" fn(
    command_buffer: *const u8,
    src_buffer: VkNonDispatchableHandle,
    dst_buffer: VkNonDispatchableHandle,
    region_count: u32,
    p_regions: *const VkBufferCopy,
) -> VkResult;

type VkCmdCopyBufferToImage = unsafe extern "system" fn(
    command_buffer: *const u8,
    src_buffer: VkNonDispatchableHandle,
    dst_image: VkNonDispatchableHandle,
    dst_image_layout: VkImageLayout,
    region_count: u32,
    p_regions: *const VkBufferImageCopy,
) -> VkResult;

type VkCmdBindIndexBuffer = unsafe extern "system" fn(
    command_buffer: *const u8,
    buffer: VkNonDispatchableHandle,
    offset: VkDeviceSize,
    index_type: VkIndexType,
) -> VkResult;

type VkCmdDrawIndexed = unsafe extern "system" fn(
    command_buffer: *const u8,
    index_count: u32,
    instance_count: u32,
    first_index: u32,
    vertex_offset: i32,
    first_instance: u32,
) -> VkResult;

type VkCmdDrawIndexedIndirect = unsafe extern "system" fn(
    command_buffer: *const u8,
    buffer: VkNonDispatchableHandle,
    offset: VkDeviceSize,
    draw_count: u32,
    stride: u32,
);

type VkCreateDescriptorSetLayout = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkDescriptorSetLayoutCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_set_layout: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyDescriptorSetLayout = unsafe extern "system" fn(
    device: *const u8,
    descriptor_set_layout: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkCreateDescriptorPool = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkDescriptorPoolCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_descriptor_pool: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkResetDescriptorPool = unsafe extern "system" fn(
    device: *const u8,
    descriptor_pool: VkNonDispatchableHandle,
    flags: VkDescriptorPoolResetFlags
) -> VkResult;

type VkDestroyDescriptorPool = unsafe extern "system" fn(
    device: *const u8,
    descriptor_pool: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkAllocateDescriptorSets = unsafe extern "system" fn(
    device: *const u8,
    p_allocate_info: *const VkDescriptorSetAllocateInfo,
    p_descriptor_sets: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkFreeDescriptorSets = unsafe extern "system" fn(
    device: *const u8,
    descriptor_pool: VkNonDispatchableHandle,
    descriptor_set_count: u32,
    p_descriptor_sets: *const VkNonDispatchableHandle,
) -> VkResult;

type VkUpdateDescriptorSets = unsafe extern "system" fn(
    device: *const u8,
    descriptor_write_count: u32,
    p_descriptor_writes: *const VkWriteDescriptorSet,
    descriptor_copy_count: u32,
    p_descriptor_copies: *const VkCopyDescriptorSet,
);

type VkCmdBindDescriptorSets = unsafe extern "system" fn(
    command_buffer: *const u8,
    pipeline_bind_point: VkPipelineBindPoint,
    layout: VkNonDispatchableHandle,
    first_set: u32,
    descriptor_set_count: u32,
    p_descriptor_sets: *const VkNonDispatchableHandle,
    dynamic_offset_count: u32,
    p_dynamic_offsets: *const u32,
) -> VkResult;

type VkGetImageMemoryRequirements = unsafe extern "system" fn(
    device: *const u8,
    image: VkNonDispatchableHandle,
    p_memory_requirements: *mut VkMemoryRequirements,
) -> VkResult;

type VkCmdPipelineBarrier = unsafe extern "system" fn(
    command_buffer: *const u8,
    src_stage_mask: VkPipelineStageFlags,
    dst_stage_mask: VkPipelineStageFlags,
    dependency_flags: VkDependencyFlags,
    memory_barrier_count: u32,
    p_memory_barriers: *const VkMemoryBarrier,
    buffer_memory_barrier_count: u32,
    p_buffer_memory_barriers: *const VkBufferMemoryBarrier,
    image_memory_barrier_count: u32,
    p_image_memory_barriers: *const VkImageMemoryBarrier
) -> VkResult;

type VkCreateSampler = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkSamplerCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_sampler: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroySampler = unsafe extern "system" fn(
    device: *const u8,
    sampler: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkCmdPushConstants = unsafe extern "system" fn(
    command_buffer: *const u8,
    layout: VkNonDispatchableHandle,
    stage_flags: VkShaderStageFlags,
    offset: u32,
    size: u32,
    p_values: *const c_void,
) -> VkResult;

type VkCreateQueryPool = unsafe extern "system" fn(
    device: *const u8,
    p_create_info: *const VkQueryPoolCreateInfo,
    p_allocator: *const AllocationCallbacks,
    p_query_pool: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyQueryPool = unsafe extern "system" fn(
    device: *const u8,
    query_pool: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkGetQueryPoolResults = unsafe extern "system" fn(
    device: *const u8,
    query_pool: VkNonDispatchableHandle,
    first_query: u32,
    query_count: u32,
    data_size: usize,
    p_data: *mut c_void,
    stride: VkDeviceSize,
    flags:VkQueryResultFlags
) -> VkResult;

type VkCmdResetQueryPool = unsafe extern "system" fn(
    command_buffer: *const u8,
    query_pool: VkNonDispatchableHandle,
    first_query: u32,
    query_count: u32,
) -> VkResult;

impl VkVulkan {

    /// Charge une fonction absente de la bibliothèque, comme celles des extensions.
    ///
    /// # Safety
    /// `T` doit être la signature exacte de `name`.
    pub(crate) unsafe fn vk_get_instance_proc<T: Copy>(&self, instance: &VkHandle, name: &'static CStr,
    ) -> Result<T, VkLoadError> {

        const { assert!(size_of::<T>() == size_of::<unsafe extern "system" fn()>(), "T doit être un pointeur de fonction") };

        let function = self
            .vk_get_instance_proc_addr(instance, name)
            .ok_or(VkLoadError::Command { name })?;

        // SAFETY: les tailles sont égales, et l'appelant garantit la signature.
        Ok(unsafe { std::mem::transmute_copy(&function) })
        
    }

    pub fn vk_get_instance_proc_addr(&self, instance: &VkHandle, name: &CStr) -> VkVoidResult {
        unsafe { (self.vk_get_instance_proc_addr)(instance.raw_ptr(), name.as_ptr()) }
    }

    /// Charge une fonction en la demandant au device, sans passer par le relais du loader.
    ///
    /// # Safety
    /// `T` doit être la signature exacte de `name`, et la valeur renvoyée ne doit servir qu'avec ce device,
    /// ses queues et ses command buffers.
    pub(crate) unsafe fn vk_get_device_proc<T: Copy>(&self, device: &VkHandle, name: &'static CStr) -> Result<T, VkLoadError> {

        const { assert!(size_of::<T>() == size_of::<unsafe extern "system" fn()>(), "T doit être un pointeur de fonction") };

        let function = self
            .vk_get_device_proc_addr(device, name)
            .ok_or(VkLoadError::Command { name })?;

        // SAFETY: les tailles sont égales, et l'appelant garantit la signature.
        Ok(unsafe { std::mem::transmute_copy(&function) })

    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetDeviceProcAddr.html>"]
    pub fn vk_get_device_proc_addr(&self, device: &VkHandle, name: &CStr) -> VkVoidResult {
        unsafe { (self.vk_get_device_proc_addr)(device.raw_ptr(), name.as_ptr()) }
    }

    pub fn vk_enumerate_instance_extension_properties(
        &self,
    ) -> Result<Vec<ExtensionProperties>, VkResult> {
        two_step_call(|count, data| unsafe {
            (self.vk_enumerate_instance_extension_properties)(ptr::null(), count, data)
        })
    }

    pub fn vk_enumerate_instance_layer_properties(
        &self,
    ) -> Result<Vec<VkLayerProperties>, VkResult> {
        two_step_call(|count, data| unsafe {
            (self.vk_enumerate_instance_layer_properties)(count, data)
        })
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateInstance.html>"]
    pub fn vk_create_instance(&self, p_create_info: &VkInstanceCreateInfo, p_instance: &mut VkHandle, ) -> VkResult {
        unsafe { (self.vk_create_instance)(p_create_info, ptr::null(), p_instance) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyInstance.html>"]
    pub fn vk_destroy_instance(&self, instance: &VkHandle) {
        unsafe { (self.vk_destroy_instance)(instance.raw_ptr(), ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkEnumeratePhysicalDevices.html>"]
    pub fn vk_enumerate_physical_devices(&self, instance: &VkHandle, physical_device: &mut Vec<VkHandle>,) -> VkResult {

        let result = two_step_call(|count, data| unsafe {
            (self.vk_enumerate_physical_devices)(instance.raw_ptr(), count, data)
        });

        if let Ok(devices) = &result {
            devices
                .iter()
                .for_each(|handle| physical_device.push(*handle));
            return VkResult::VK_SUCCESS;
        }

        result.err().unwrap()

    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceProperties.html>"]
    pub fn vk_get_physical_device_properties(
        &self,
        physical_device: &VkHandle,
        physical_device_properties: &mut VkPhysicalDeviceProperties,
    ) -> VkVoidResult {
        unsafe {
            (self.vk_get_physical_device_properties)(
                physical_device.raw_ptr(),
                physical_device_properties,
            )
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceFeatures.html>"]
    pub fn vk_get_physical_device_features(
        &self,
        physical_device: &VkHandle,
        physical_device_features: &mut VkPhysicalDeviceFeatures,
    ) -> VkVoidResult {
        unsafe {
            (self.vk_get_physical_device_features)(
                physical_device.raw_ptr(),
                physical_device_features,
            )
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceQueueFamilyProperties.html>"]
    pub fn vk_get_physical_device_queue_family_properties(
        &self,
        physical_device: &VkHandle,
        queue_family_properties: &mut Vec<VkQueueFamilyProperties>,
    ) {
        two_step_call_void(|count, data| unsafe {
            (self.vk_get_physical_device_queue_family_properties)(
                physical_device.raw_ptr(),
                count,
                data,
            )
        })
            .unwrap()
            .iter()
            .for_each(|properties| {
                queue_family_properties.push(properties.clone());
            })
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateDevice.html>"]
    pub fn vk_create_device(&self, physical_device: &VkHandle, p_create_info: &VkDeviceCreateInfo, p_device: &mut VkHandle,) -> VkResult {
        unsafe {
            (self.vk_create_device)(physical_device.raw_ptr(), p_create_info, ptr::null(), p_device,)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyDevice.html>"]
    pub fn vk_destroy_device(&self, device: &VkHandle) -> VkVoidResult {
        unsafe { (self.vk_destroy_device)(device.raw_ptr(), ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkEnumerateDeviceExtensionProperties.html>"]
    pub fn vk_enumerate_device_extension_properties(&self, physical_device: &VkHandle, extension_properties: &mut Vec<ExtensionProperties>, ) -> VkResult {
        let result = two_step_call(|count, data| unsafe {
            (self.vk_enumerate_device_extension_properties)(
                physical_device.raw_ptr(),
                ptr::null(),
                count,
                data,
            )
        });
        if let Ok(devices) = &result {
            devices
                .iter()
                .for_each(|properties| extension_properties.push(properties.clone()));
            return VkResult::VK_SUCCESS;
        }
        result.err().unwrap()
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceMemoryProperties.html>"]
    pub fn vk_get_physical_device_memory_properties(&self, physical_device: &VkHandle, p_memory_properties: &mut VkPhysicalDeviceMemoryProperties) {
        unsafe {
            (self.vk_get_physical_device_memory_properties)(physical_device.raw_ptr(), p_memory_properties)
        }
    }
}

impl VkVulkanDevice {

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetDeviceQueue.html>"]
    pub fn vk_get_device_queue(&self, device: &VkHandle, queue_family_index: u32, queue_index: u32, p_queue: &mut VkHandle, ) -> VkVoidResult {
        unsafe {
            (self.vk_get_device_queue)(device.raw_ptr(), queue_family_index, queue_index, p_queue)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateImage.html>"]
    pub fn vk_create_image(&self, device: &VkHandle, p_create_info: &VkImageCreateInfo, p_image: &mut VkNonDispatchableHandle, ) -> VkResult {
        unsafe {
            (self.vk_create_image)(device.raw_ptr(), p_create_info, ptr::null(), p_image)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyImage.html>"]
    pub fn vk_destroy_image(&self, device: &VkHandle, image: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe { (self.vk_destroy_image)(device.raw_ptr(), image, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateImageView.html>"]
    pub fn vk_create_image_view(&self, device: &VkHandle, p_create_info: &VkImageViewCreateInfo, p_image_view: &mut VkNonDispatchableHandle,) -> VkResult {
        unsafe {
            (self.vk_create_image_view)(device.raw_ptr(), p_create_info, ptr::null(), p_image_view)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyImageView.html>"]
    pub fn vk_destroy_image_view(&self, device: &VkHandle, image_view: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe { (self.vk_destroy_image_view)(device.raw_ptr(), image_view, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateShaderModule.html>"]
    pub fn vk_create_shader_module(&self, device: &VkHandle, p_create_info: &VkShaderModuleCreateInfo, p_shader_module: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_shader_module)(device.raw_ptr(), p_create_info, ptr::null(), p_shader_module)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyShaderModule.html>"]
    pub fn vk_destroy_shader_module(&self, device: &VkHandle, shader_module: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe {
            (self.vk_destroy_shader_module)(device.raw_ptr(), shader_module, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreatePipelineLayout.html>"]
    pub fn vk_create_pipeline_layout(&self, device: &VkHandle, p_create_info: &VkPipelineLayoutCreateInfo, p_pipeline_layout: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_pipeline_layout)(device.raw_ptr(), p_create_info, ptr::null(), p_pipeline_layout)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyPipelineLayout.html>"]
    pub fn vk_destroy_pipeline_layout(&self, device: &VkHandle, pipeline_layout: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe {
            (self.vk_destroy_pipeline_layout)(device.raw_ptr(), pipeline_layout, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateRenderPass.html>"]
    pub fn vk_create_render_pass(&self, device: &VkHandle, p_create_info: &VkRenderPassCreateInfo, p_render_pass: &mut VkNonDispatchableHandle, ) -> VkResult {
        unsafe {
            (self.vk_create_render_pass)(device.raw_ptr(), p_create_info, ptr::null(), p_render_pass)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyRenderPass.html>"]
    pub fn vk_destroy_render_pass(&self, device: &VkHandle, render_pass: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe {
            (self.vk_destroy_render_pass)(device.raw_ptr(), render_pass, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateGraphicsPipelines.html>"]
    pub fn vk_create_graphics_pipelines(&self, device: &VkHandle, p_create_infos: &[VkGraphicsPipelineCreateInfo], p_pipelines: &mut [VkNonDispatchableHandle]) {
        unsafe {
            (self.vk_create_graphics_pipelines)(device.raw_ptr(), VkNonDispatchableHandle::default(), p_create_infos.len() as _, p_create_infos.as_ptr(), ptr::null(), p_pipelines.as_mut_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyPipeline.html>"]
    pub fn vk_destroy_pipeline(&self, device: &VkHandle, pipeline: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe {
            (self.vk_destroy_pipeline)(device.raw_ptr(), pipeline, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateFramebuffer.html>"]
    pub fn vk_create_framebuffer(&self, device: &VkHandle, p_create_infos: &VkFramebufferCreateInfo, p_framebuffer: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_framebuffer)(device.raw_ptr(), p_create_infos, ptr::null(), p_framebuffer)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyPipeline.html>"]
    pub fn vk_destroy_framebuffer(&self, device: &VkHandle, framebuffer: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe {
            (self.vk_destroy_framebuffer)(device.raw_ptr(), framebuffer, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateCommandPool.html>"]
    pub fn vk_create_command_pool(&self, device: &VkHandle, p_create_infos: &VkCommandPoolCreateInfo, p_command_pool: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_command_pool)(device.raw_ptr(), p_create_infos, ptr::null(), p_command_pool)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyCommandPool.html>"]
    pub fn vk_destroy_command_pool(&self, device: &VkHandle, command_pool: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe {
            (self.vk_destroy_command_pool)(device.raw_ptr(), command_pool, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateGraphicsPipelines.html>"]
    pub fn vk_allocate_command_buffers(&self, device: &VkHandle, p_allocate_infos: &VkCommandBufferAllocateInfo, p_command_buffers: &mut [VkHandle]) -> VkResult{
        unsafe {
            (self.vk_allocate_command_buffers)(device.raw_ptr(), p_allocate_infos, p_command_buffers.as_mut_ptr())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkBeginCommandBuffer.html>"]
    pub fn vk_begin_command_buffer(&self, command_buffer: &VkHandle, p_begin_info: &VkCommandBufferBeginInfo) -> VkResult {
        unsafe {
            (self.vk_begin_command_buffer)(command_buffer.raw_ptr(), p_begin_info)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBeginRenderPass.html>"]
    pub fn vk_cmd_begin_render_pass(&self, command_buffer: &VkHandle, p_begin_info: &VkRenderPassBeginInfo, contents: VkSubpassContents) {
        unsafe {
            (self.vk_cmd_begin_render_pass)(command_buffer.raw_ptr(), p_begin_info, contents)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBindPipeline.html>"]
    pub fn vk_cmd_bind_pipeline(&self, command_buffer: &VkHandle, pipeline_bind_point: VkPipelineBindPoint, pipeline: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_cmd_bind_pipeline)(command_buffer.raw_ptr(), pipeline_bind_point, pipeline)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetViewport.html>"]
    pub fn vk_cmd_set_viewport(&self, command_buffer: &VkHandle, first_viewport: u32, viewport_count: u32, p_viewports: &[VkViewport]) {
        unsafe {
            (self.vk_cmd_set_viewport)(command_buffer.raw_ptr(), first_viewport, viewport_count, p_viewports.as_ptr())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetScissor.html>"]
    pub fn vk_cmd_set_scissor(&self, command_buffer: &VkHandle, first_scissor: u32, scissor_count: u32, p_scissors: &[VkRect2D]) {
        unsafe {
            (self.vk_cmd_set_scissor)(command_buffer.raw_ptr(), first_scissor, scissor_count, p_scissors.as_ptr())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDraw.html>"]
    pub fn vk_cmd_draw(&self, command_buffer: &VkHandle, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) {
        unsafe {
            (self.vk_cmd_draw)(command_buffer.raw_ptr(), vertex_count, instance_count, first_vertex, first_instance)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdEndRenderPass.html>"]
    pub fn vk_cmd_end_render_pass(&self, command_buffer: &VkHandle) {
        unsafe {
            (self.vk_cmd_end_render_pass)(command_buffer.raw_ptr())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkEndCommandBuffer.html>"]
    pub fn vk_end_command_buffer(&self, command_buffer: &VkHandle) -> VkResult {
        unsafe {
            (self.vk_end_command_buffer)(command_buffer.raw_ptr())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateSemaphore.html>"]
    pub fn vk_create_semaphore(&self, device: &VkHandle, p_create_infos: &VkSemaphoreCreateInfo, p_semaphore: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_semaphore)(device.raw_ptr(), p_create_infos, ptr::null(), p_semaphore)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroySemaphore.html>"]
    pub fn vk_destroy_semaphore(&self, device: &VkHandle, semaphore: VkNonDispatchableHandle) -> VkVoidResult {
        unsafe {
            (self.vk_destroy_semaphore)(device.raw_ptr(), semaphore, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkQueueSubmit.html>"]
    pub fn vk_queue_submit(&self, queue: &VkHandle, p_submit_infos: &[VkSubmitInfo], fence: VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_queue_submit)(queue.raw_ptr(), p_submit_infos.len() as _, p_submit_infos.as_ptr(), fence)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDeviceWaitIdle.html>"]
    pub fn vk_device_wait_idle(&self, device: &VkHandle) -> VkResult {
        unsafe {
            (self.vk_device_wait_idle)(device.raw_ptr())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/VkQueue.html>"]
    pub fn vk_queue_wait_idle(&self, queue: &VkHandle) -> VkResult {
        unsafe {
            (self.vk_queue_wait_idle)(queue.raw_ptr())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkResetCommandBuffer.html>"]
    pub fn vk_reset_command_buffer(&self, command_buffer: &VkHandle, flags: VkCommandBufferResetFlags) -> VkResult {
        unsafe {
            (self.vk_reset_command_buffer)(command_buffer.raw_ptr(), flags)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateFence.html>"]
    pub fn vk_create_fence(&self, device: &VkHandle, p_create_infos: &VkFenceCreateInfo, p_fence: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_fence)(device.raw_ptr(), p_create_infos, ptr::null(), p_fence)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyFence.html>"]
    pub fn vk_destroy_fence(&self, device: &VkHandle, fence: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_destroy_fence)(device.raw_ptr(), fence, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkWaitForFences.html>"]
    pub fn vk_wait_for_fences(&self, device: &VkHandle, fences: &[VkNonDispatchableHandle], wait_all: VkBool32, timeout: u64) -> VkResult {
        unsafe {
            (self.vk_wait_for_fences)(device.raw_ptr(), fences.len() as _, fences.as_ptr(), wait_all, timeout)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkResetFences.html>"]
    pub fn vk_reset_fences(&self, device: &VkHandle, fences: &[VkNonDispatchableHandle]) -> VkResult {
        unsafe {
            (self.vk_reset_fences)(device.raw_ptr(), fences.len() as _, fences.as_ptr())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateBuffer.html>"]
    pub fn vk_create_buffer(&self, device: &VkHandle, p_create_infos: &VkBufferCreateInfo, p_buffer: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_buffer)(device.raw_ptr(), p_create_infos, ptr::null(), p_buffer)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyBuffer.html>"]
    pub fn vk_destroy_buffer(&self, device: &VkHandle, buffer: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_destroy_buffer)(device.raw_ptr(), buffer, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetBufferMemoryRequirements.html>"]
    pub fn vk_get_buffer_memory_requirements(&self, device: &VkHandle, buffer: VkNonDispatchableHandle, p_memory_requirements: &mut VkMemoryRequirements) {
        unsafe {
            (self.vk_get_buffer_memory_requirements)(device.raw_ptr(), buffer, p_memory_requirements);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkAllocateMemory.html>"]
    pub fn vk_allocate_memory(&self, device: &VkHandle, p_allocate_infos: &VkMemoryAllocateInfo, p_device_memory: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_allocate_memory)(device.raw_ptr(), p_allocate_infos, ptr::null(), p_device_memory)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkFreeMemory.html>"]
    pub fn vk_free_memory(&self, device: &VkHandle, memory: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_free_memory)(device.raw_ptr(), memory, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkBindBufferMemory.html>"]
    pub fn vk_bind_buffer_memory(&self, device: &VkHandle, buffer: VkNonDispatchableHandle, memory: VkNonDispatchableHandle, offset: VkDeviceSize) -> VkResult {
        unsafe {
            (self.vk_bind_buffer_memory)(device.raw_ptr(), buffer, memory, offset)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkBindImageMemory.html>"]
    pub fn vk_bind_image_memory(&self, device: &VkHandle, image: VkNonDispatchableHandle, memory: VkNonDispatchableHandle, offset: VkDeviceSize) -> VkResult {
        unsafe {
            (self.vk_bind_image_memory)(device.raw_ptr(), image, memory, offset)
        }
    }


    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkMapMemory.html>"]
    pub fn vk_map_memory(&self, device: &VkHandle, memory: VkNonDispatchableHandle, offset: VkDeviceSize, size: VkDeviceSize, flags: VkMemoryMapFlags, pp_data: &mut *mut c_void) -> VkResult {
        unsafe {
            (self.vk_map_memory)(device.raw_ptr(), memory, offset, size, flags, pp_data)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkUnmapMemory.html>"]
    pub fn vk_unmap_memory(&self, device: &VkHandle, memory: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_unmap_memory)(device.raw_ptr(), memory);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBindVertexBuffers.html>"]
    pub fn vk_cmd_bind_vertex_buffer(&self, command_buffer: &VkHandle, first_binding: u32, binding_count: u32, p_buffers: &[VkNonDispatchableHandle], p_offsets: &[VkDeviceSize]) {
        unsafe {
            (self.vk_cmd_bind_vertex_buffer)(command_buffer.raw_ptr(), first_binding, binding_count, p_buffers.as_ptr(), p_offsets.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyBuffer.html>"]
    pub fn vk_cmd_copy_buffer(&self, command_buffer: &VkHandle, src_buffer: VkNonDispatchableHandle, dst_buffer: VkNonDispatchableHandle, p_regions: &[VkBufferCopy]) {
        unsafe {
            (self.vk_cmd_copy_buffer)(command_buffer.raw_ptr(), src_buffer, dst_buffer, p_regions.len() as _, p_regions.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyBufferToImage.html>"]
    pub fn vk_cmd_copy_buffer_to_image(&self, command_buffer: &VkHandle, src_buffer: VkNonDispatchableHandle, dst_image: VkNonDispatchableHandle, dst_image_layout: VkImageLayout, p_regions: &[VkBufferImageCopy]) {
        unsafe {
            (self.vk_cmd_copy_buffer_to_image)(command_buffer.raw_ptr(), src_buffer, dst_image, dst_image_layout, p_regions.len() as _, p_regions.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBindIndexBuffer.html>"]
    pub fn vk_cmd_bind_index_buffer(&self, command_buffer: &VkHandle, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, index_type: VkIndexType) {
        unsafe {
            (self.vk_cmd_bind_index_buffer)(command_buffer.raw_ptr(), buffer, offset, index_type);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDrawIndexed.html>"]
    pub fn vk_cmd_draw_indexed(&self, command_buffer: &VkHandle, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32) {
        unsafe {
            (self.vk_cmd_draw_indexed)(command_buffer.raw_ptr(), index_count, instance_count, first_index, vertex_offset, first_instance);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDrawIndexedIndirect.html>"]
    pub fn vk_cmd_draw_indexed_indirect(
        &self,
        command_buffer: &VkHandle,
        buffer: VkNonDispatchableHandle,
        offset: VkDeviceSize,
        draw_count: u32,
        stride: u32,
    ) {
        unsafe {
            (self.vk_cmd_draw_indexed_indirect)(command_buffer.raw_ptr(), buffer, offset, draw_count, stride);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateDescriptorSetLayout.html>"]
    pub fn vk_create_descriptor_set_layout(&self, device: &VkHandle, p_create_info: &VkDescriptorSetLayoutCreateInfo, p_set_layout: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_descriptor_set_layout)(device.raw_ptr(), p_create_info, ptr::null(), p_set_layout)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyDescriptorSetLayout.html>"]
    pub fn vk_destroy_descriptor_set_layout(&self, device: &VkHandle, descriptor_set_layout: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_destroy_descriptor_set_layout)(device.raw_ptr(), descriptor_set_layout, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateDescriptorPool.html>"]
    pub fn vk_create_descriptor_pool(&self, device: &VkHandle, p_create_info: &VkDescriptorPoolCreateInfo, p_descriptor_pool: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_descriptor_pool)(device.raw_ptr(), p_create_info, ptr::null(), p_descriptor_pool)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkResetDescriptorPool.html>"]
    pub fn vk_reset_descriptor_pool(&self, device: &VkHandle, descriptor_pool: VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_reset_descriptor_pool)(device.raw_ptr(), descriptor_pool, VkDescriptorPoolResetFlags::empty())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyDescriptorPool.html>"]
    pub fn vk_destroy_descriptor_pool(&self, device: &VkHandle, descriptor_pool: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_destroy_descriptor_pool)(device.raw_ptr(), descriptor_pool, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkAllocateDescriptorSets.html>"]
    pub fn vk_allocate_descriptor_sets(&self, device: &VkHandle, p_allocate_infos: &VkDescriptorSetAllocateInfo, p_descriptor_sets: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_allocate_descriptor_sets)(device.raw_ptr(), p_allocate_infos, p_descriptor_sets)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkFreeDescriptorSets.html>"]
    pub fn vk_free_descriptor_sets(&self, device: &VkHandle, descriptor_pool: VkNonDispatchableHandle, p_descriptor_sets: &[VkNonDispatchableHandle]) {
        unsafe {
            (self.vk_free_descriptor_sets)(device.raw_ptr(), descriptor_pool, p_descriptor_sets.len() as _, p_descriptor_sets.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkUpdateDescriptorSets.html>"]
    pub fn vk_update_descriptor_sets(&self, device: &VkHandle, p_descriptor_writes: &[VkWriteDescriptorSet], p_descriptor_copies: &[VkCopyDescriptorSet]) {
        unsafe {
            (self.vk_update_descriptor_sets)(device.raw_ptr(), p_descriptor_writes.len() as _, p_descriptor_writes.as_ptr(), p_descriptor_copies.len() as _, p_descriptor_copies.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBindDescriptorSets.html>"]
    pub fn vk_cmd_bind_descriptor_sets(&self, command_buffer: &VkHandle, pipeline_bind_point: VkPipelineBindPoint, layout: VkNonDispatchableHandle, first_set: u32, p_descriptor_sets: &[VkNonDispatchableHandle], p_dynamic_offsets: &[u32]) {
        unsafe {
            (self.vk_cmd_bind_descriptor_sets)(command_buffer.raw_ptr(), pipeline_bind_point, layout, first_set, p_descriptor_sets.len() as _, p_descriptor_sets.as_ptr(), p_dynamic_offsets.len() as _, p_dynamic_offsets.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetImageMemoryRequirements.html>"]
    pub fn vk_get_image_memory_requirements(&self, device: &VkHandle, image: VkNonDispatchableHandle, p_memory_requirements: &mut VkMemoryRequirements) {
        unsafe {
            (self.vk_get_image_memory_requirements)(device.raw_ptr(), image, p_memory_requirements);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdPipelineBarrier.html>"]
    pub fn vk_cmd_pipeline_barrier(
        &self, command_buffer: &VkHandle,
        src_stage_mask: VkPipelineStageFlags, dst_stage_mask: VkPipelineStageFlags, dependency_flags: VkDependencyFlags,
        p_memory_barriers: &[VkMemoryBarrier],
        p_buffer_memory_barriers: &[VkBufferMemoryBarrier],
        p_image_memory_barriers: &[VkImageMemoryBarrier]
    ) {
        unsafe {
            (self.vk_cmd_pipeline_barrier)(
                command_buffer.raw_ptr(),
                src_stage_mask, dst_stage_mask, dependency_flags,
                p_memory_barriers.len() as _, p_memory_barriers.as_ptr(),
                p_buffer_memory_barriers.len() as _, p_buffer_memory_barriers.as_ptr(),
                p_image_memory_barriers.len() as _, p_image_memory_barriers.as_ptr(),
            );
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateSampler.html>"]
    pub fn vk_create_sampler(&self, device: &VkHandle, p_create_infos: &VkSamplerCreateInfo, p_sampler: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe {
            (self.vk_create_sampler)(device.raw_ptr(), p_create_infos, ptr::null(), p_sampler)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroySampler.html>"]
    pub fn vk_destroy_sampler(&self, device: &VkHandle, sampler: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_destroy_sampler)(device.raw_ptr(), sampler, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdPushConstants.html>"]
    /// # Safety
    /// `p_values` must point to valid memory of at least `size` bytes for the duration of the call.
    pub unsafe fn vk_cmd_push_constants(&self, command_buffer: &VkHandle, layout: VkNonDispatchableHandle, stage_flags: VkShaderStageFlags, offset: u32, size: u32, p_values: *const c_void) {
        unsafe {
            (self.vk_cmd_push_constants)(command_buffer.raw_ptr(), layout,  stage_flags, offset, size, p_values);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateQueryPool.html>"]
    pub fn vk_create_query_pool(&self, device: &VkHandle, p_create_info: &VkQueryPoolCreateInfo, p_query_pool: &mut VkNonDispatchableHandle, ) -> VkResult {
        unsafe {
            (self.vk_create_query_pool)(device.raw_ptr(), p_create_info, ptr::null(), p_query_pool)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyQueryPool.html>"]
    pub fn vk_destroy_query_pool(&self, device: &VkHandle, query_pool: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_destroy_query_pool)(device.raw_ptr(), query_pool, ptr::null())
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetQueryPoolResults.html>"]
    /// # Safety
    /// `p_data` must point to a valid writable buffer of at least `data_size` bytes.
    pub unsafe fn vk_get_query_pool_results(
        &self, device: &VkHandle, query_pool: VkNonDispatchableHandle,
        first_query: u32, query_count: u32, data_size: usize,
        p_data: *mut c_void, stride: VkDeviceSize,
        flags: VkQueryResultFlags
    ) -> VkResult {
        unsafe {
            (self.vk_get_query_pool_results)(device.raw_ptr(), query_pool, first_query, query_count, data_size, p_data, stride, flags)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdResetQueryPool.html>"]
    pub fn vk_cmd_reset_query_pool(&self, command_buffer: &VkHandle, query_pool: VkNonDispatchableHandle, first_query: u32, query_count: u32) {
        unsafe {
            (self.vk_cmd_reset_query_pool)(command_buffer.raw_ptr(), query_pool, first_query, query_count);
        }
    }

}