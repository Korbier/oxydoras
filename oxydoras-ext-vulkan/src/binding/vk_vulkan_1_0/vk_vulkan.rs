use std::ffi::{CStr, c_char, c_void};
use std::ptr;
use crate::binding::vk_allocator::VkAllocationCallbacks;
use crate::binding::vk_device_fn::VkDeviceFn;
use crate::binding::vk_loader::VkLoader;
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
use crate::binding::vk_vulkan_1_0::vk_extension_properties::VkExtensionProperties;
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

#[derive(Debug)]
pub struct VkVulkan10 {
    vk_get_instance_proc_addr: VkGetInstanceProcAddr,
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
    vk_get_device_queue: VkDeviceFn<VkGetDeviceQueue>,
    vk_enumerate_device_extension_properties: VkEnumerateDeviceExtensionProperties,
    vk_create_image: VkDeviceFn<VkCreateImage>,
    vk_destroy_image: VkDeviceFn<VkDestroyImage>,
    vk_create_image_view: VkDeviceFn<VkCreateImageView>,
    vk_destroy_image_view: VkDeviceFn<VkDestroyImageView>,
    vk_create_shader_module: VkDeviceFn<VkCreateShaderModule>,
    vk_destroy_shader_module: VkDeviceFn<VkDestroyShaderModule>,
    vk_create_pipeline_layout: VkDeviceFn<VkCreatePipelineLayout>,
    vk_destroy_pipeline_layout: VkDeviceFn<VkDestroyPipelineLayout>,
    vk_create_render_pass: VkDeviceFn<VkCreateRenderPass>,
    vk_destroy_render_pass: VkDeviceFn<VkDestroyRenderPass>,
    vk_create_graphics_pipelines: VkDeviceFn<VkCreateGraphicsPipelines>,
    vk_destroy_pipeline: VkDeviceFn<VkDestroyPipeline>,
    vk_create_framebuffer: VkDeviceFn<VkCreateFramebuffer>,
    vk_destroy_framebuffer: VkDeviceFn<VkDestroyFramebuffer>,
    vk_create_command_pool: VkDeviceFn<VkCreateCommandPool>,
    vk_destroy_command_pool: VkDeviceFn<VkDestroyCommandPool>,
    vk_allocate_command_buffers: VkDeviceFn<VkAllocateCommandBuffers>,
    vk_free_command_buffers: VkDeviceFn<VkFreeCommandBuffers>,
    vk_begin_command_buffer: VkDeviceFn<VkBeginCommandBuffer>,
    vk_cmd_begin_render_pass: VkDeviceFn<VkCmdBeginRenderPass>,
    vk_cmd_bind_pipeline: VkDeviceFn<VkCmdBindPipeline>,
    vk_cmd_set_viewport: VkDeviceFn<VkCmdSetViewport>,
    vk_cmd_set_scissor: VkDeviceFn<VkCmdSetScissor>,
    vk_cmd_draw: VkDeviceFn<VkCmdDraw>,
    vk_cmd_end_render_pass: VkDeviceFn<VkCmdEndRenderPass>,
    vk_end_command_buffer: VkDeviceFn<VkEndCommandBuffer>,
    vk_create_semaphore: VkDeviceFn<VkCreateSemaphore>,
    vk_destroy_semaphore: VkDeviceFn<VkDestroySemaphore>,
    vk_queue_submit: VkDeviceFn<VkQueueSubmit>,
    vk_device_wait_idle: VkDeviceFn<VkDeviceWaitIdle>,
    vk_queue_wait_idle: VkDeviceFn<VkQueueWaitIdle>,
    vk_reset_command_buffer: VkDeviceFn<VkResetCommandBuffer>,
    vk_create_fence: VkDeviceFn<VkCreateFence>,
    vk_destroy_fence: VkDeviceFn<VkDestroyFence>,
    vk_wait_for_fences: VkDeviceFn<VkWaitForFences>,
    vk_reset_fences: VkDeviceFn<VkResetFences>,
    vk_create_buffer: VkDeviceFn<VkCreateBuffer>,
    vk_destroy_buffer: VkDeviceFn<VkDestroyBuffer>,
    vk_get_buffer_memory_requirements: VkDeviceFn<VkGetBufferMemoryRequirements>,
    vk_get_physical_device_memory_properties: VkGetPhysicalDeviceMemoryProperties,
    vk_allocate_memory: VkDeviceFn<VkAllocateMemory>,
    vk_free_memory: VkDeviceFn<VkFreeMemory>,
    vk_bind_buffer_memory: VkDeviceFn<VkBindBufferMemory>,
    vk_bind_image_memory: VkDeviceFn<VkBindImageMemory>,
    vk_map_memory: VkDeviceFn<VkMapMemory>,
    vk_unmap_memory: VkDeviceFn<VkUnmapMemory>,
    vk_cmd_bind_vertex_buffers: VkDeviceFn<VkCmdBindVertexBuffers>,
    vk_cmd_copy_buffer: VkDeviceFn<VkCmdCopyBuffer>,
    vk_cmd_copy_buffer_to_image: VkDeviceFn<VkCmdCopyBufferToImage>,
    vk_cmd_bind_index_buffer: VkDeviceFn<VkCmdBindIndexBuffer>,
    vk_cmd_draw_indexed: VkDeviceFn<VkCmdDrawIndexed>,
    vk_cmd_draw_indexed_indirect: VkDeviceFn<VkCmdDrawIndexedIndirect>,
    vk_create_descriptor_set_layout: VkDeviceFn<VkCreateDescriptorSetLayout>,
    vk_destroy_descriptor_set_layout: VkDeviceFn<VkDestroyDescriptorSetLayout>,
    vk_create_descriptor_pool: VkDeviceFn<VkCreateDescriptorPool>,
    vk_reset_descriptor_pool: VkDeviceFn<VkResetDescriptorPool>,
    vk_destroy_descriptor_pool: VkDeviceFn<VkDestroyDescriptorPool>,
    vk_allocate_descriptor_sets: VkDeviceFn<VkAllocateDescriptorSets>,
    vk_free_descriptor_sets: VkDeviceFn<VkFreeDescriptorSets>,
    vk_update_descriptor_sets: VkDeviceFn<VkUpdateDescriptorSets>,
    vk_cmd_bind_descriptor_sets: VkDeviceFn<VkCmdBindDescriptorSets>,
    vk_get_image_memory_requirements: VkDeviceFn<VkGetImageMemoryRequirements>,
    vk_cmd_pipeline_barrier: VkDeviceFn<VkCmdPipelineBarrier>,
    vk_create_sampler: VkDeviceFn<VkCreateSampler>,
    vk_destroy_sampler: VkDeviceFn<VkDestroySampler>,
    vk_cmd_push_constants: VkDeviceFn<VkCmdPushConstants>,
    vk_create_query_pool: VkDeviceFn<VkCreateQueryPool>,
    vk_destroy_query_pool: VkDeviceFn<VkDestroyQueryPool>,
    vk_get_query_pool_results: VkDeviceFn<VkGetQueryPoolResults>,
    vk_cmd_reset_query_pool: VkDeviceFn<VkCmdResetQueryPool>,
}

impl VkVulkan10 {
    pub(crate) fn new(loader: &VkLoader) -> Result<Self, VkLoadError> {
        // SAFETY: chaque type est la signature de la fonction demandée.
        Ok(Self {
            vk_get_instance_proc_addr: unsafe { loader.get(c"vkGetInstanceProcAddr")? },
            vk_enumerate_instance_extension_properties: unsafe { loader.get(c"vkEnumerateInstanceExtensionProperties")? },
            vk_enumerate_instance_layer_properties: unsafe { loader.get(c"vkEnumerateInstanceLayerProperties")? },
            vk_create_instance: unsafe { loader.get(c"vkCreateInstance")? },
            vk_destroy_instance: unsafe { loader.get(c"vkDestroyInstance")? },
            vk_enumerate_physical_devices: unsafe { loader.get(c"vkEnumeratePhysicalDevices")? },
            vk_get_physical_device_properties: unsafe { loader.get(c"vkGetPhysicalDeviceProperties")? },
            vk_get_physical_device_features: unsafe { loader.get(c"vkGetPhysicalDeviceFeatures")? },
            vk_get_physical_device_queue_family_properties: unsafe { loader.get(c"vkGetPhysicalDeviceQueueFamilyProperties")? },
            vk_create_device: unsafe { loader.get(c"vkCreateDevice")? },
            vk_destroy_device: unsafe { loader.get(c"vkDestroyDevice")? },
            vk_get_device_queue: unsafe { loader.get_device(c"vkGetDeviceQueue")? },
            vk_enumerate_device_extension_properties: unsafe { loader.get(c"vkEnumerateDeviceExtensionProperties")? },
            vk_create_image: unsafe { loader.get_device(c"vkCreateImage")? },
            vk_destroy_image: unsafe { loader.get_device(c"vkDestroyImage")? },
            vk_create_image_view: unsafe { loader.get_device(c"vkCreateImageView")? },
            vk_destroy_image_view: unsafe { loader.get_device(c"vkDestroyImageView")? },
            vk_create_shader_module: unsafe { loader.get_device(c"vkCreateShaderModule")? },
            vk_destroy_shader_module: unsafe { loader.get_device(c"vkDestroyShaderModule")? },
            vk_create_pipeline_layout: unsafe { loader.get_device(c"vkCreatePipelineLayout")? },
            vk_destroy_pipeline_layout: unsafe { loader.get_device(c"vkDestroyPipelineLayout")? },
            vk_create_render_pass: unsafe { loader.get_device(c"vkCreateRenderPass")? },
            vk_destroy_render_pass: unsafe { loader.get_device(c"vkDestroyRenderPass")? },
            vk_create_graphics_pipelines: unsafe { loader.get_device(c"vkCreateGraphicsPipelines")? },
            vk_destroy_pipeline: unsafe { loader.get_device(c"vkDestroyPipeline")? },
            vk_create_framebuffer: unsafe { loader.get_device(c"vkCreateFramebuffer")? },
            vk_destroy_framebuffer: unsafe { loader.get_device(c"vkDestroyFramebuffer")? },
            vk_create_command_pool: unsafe { loader.get_device(c"vkCreateCommandPool")? },
            vk_destroy_command_pool: unsafe { loader.get_device(c"vkDestroyCommandPool")? },
            vk_allocate_command_buffers: unsafe { loader.get_device(c"vkAllocateCommandBuffers")? },
            vk_free_command_buffers: unsafe { loader.get_device(c"vkFreeCommandBuffers")? },
            vk_begin_command_buffer: unsafe { loader.get_device(c"vkBeginCommandBuffer")? },
            vk_cmd_begin_render_pass: unsafe { loader.get_device(c"vkCmdBeginRenderPass")? },
            vk_cmd_bind_pipeline: unsafe { loader.get_device(c"vkCmdBindPipeline")? },
            vk_cmd_set_viewport: unsafe { loader.get_device(c"vkCmdSetViewport")? },
            vk_cmd_set_scissor: unsafe { loader.get_device(c"vkCmdSetScissor")? },
            vk_cmd_draw: unsafe { loader.get_device(c"vkCmdDraw")? },
            vk_cmd_end_render_pass: unsafe { loader.get_device(c"vkCmdEndRenderPass")? },
            vk_end_command_buffer: unsafe { loader.get_device(c"vkEndCommandBuffer")? },
            vk_create_semaphore: unsafe { loader.get_device(c"vkCreateSemaphore")? },
            vk_destroy_semaphore: unsafe { loader.get_device(c"vkDestroySemaphore")? },
            vk_queue_submit: unsafe { loader.get_device(c"vkQueueSubmit")? },
            vk_device_wait_idle: unsafe { loader.get_device(c"vkDeviceWaitIdle")? },
            vk_queue_wait_idle: unsafe { loader.get_device(c"vkQueueWaitIdle")? },
            vk_reset_command_buffer: unsafe { loader.get_device(c"vkResetCommandBuffer")? },
            vk_create_fence: unsafe { loader.get_device(c"vkCreateFence")? },
            vk_destroy_fence: unsafe { loader.get_device(c"vkDestroyFence")? },
            vk_wait_for_fences: unsafe { loader.get_device(c"vkWaitForFences")? },
            vk_reset_fences: unsafe { loader.get_device(c"vkResetFences")? },
            vk_create_buffer: unsafe { loader.get_device(c"vkCreateBuffer")? },
            vk_destroy_buffer: unsafe { loader.get_device(c"vkDestroyBuffer")? },
            vk_get_buffer_memory_requirements: unsafe { loader.get_device(c"vkGetBufferMemoryRequirements")? },
            vk_get_physical_device_memory_properties: unsafe { loader.get(c"vkGetPhysicalDeviceMemoryProperties")? },
            vk_allocate_memory: unsafe { loader.get_device(c"vkAllocateMemory")? },
            vk_free_memory: unsafe { loader.get_device(c"vkFreeMemory")? },
            vk_bind_buffer_memory: unsafe { loader.get_device(c"vkBindBufferMemory")? },
            vk_bind_image_memory: unsafe { loader.get_device(c"vkBindImageMemory")? },
            vk_map_memory: unsafe { loader.get_device(c"vkMapMemory")? },
            vk_unmap_memory: unsafe { loader.get_device(c"vkUnmapMemory")? },
            vk_cmd_bind_vertex_buffers: unsafe { loader.get_device(c"vkCmdBindVertexBuffers")? },
            vk_cmd_copy_buffer: unsafe { loader.get_device(c"vkCmdCopyBuffer")? },
            vk_cmd_copy_buffer_to_image: unsafe { loader.get_device(c"vkCmdCopyBufferToImage")? },
            vk_cmd_bind_index_buffer: unsafe { loader.get_device(c"vkCmdBindIndexBuffer")? },
            vk_cmd_draw_indexed: unsafe { loader.get_device(c"vkCmdDrawIndexed")? },
            vk_cmd_draw_indexed_indirect: unsafe { loader.get_device(c"vkCmdDrawIndexedIndirect")? },
            vk_create_descriptor_set_layout: unsafe { loader.get_device(c"vkCreateDescriptorSetLayout")? },
            vk_destroy_descriptor_set_layout: unsafe { loader.get_device(c"vkDestroyDescriptorSetLayout")? },
            vk_create_descriptor_pool: unsafe { loader.get_device(c"vkCreateDescriptorPool")? },
            vk_reset_descriptor_pool: unsafe { loader.get_device(c"vkResetDescriptorPool")? },
            vk_destroy_descriptor_pool: unsafe { loader.get_device(c"vkDestroyDescriptorPool")? },
            vk_allocate_descriptor_sets: unsafe { loader.get_device(c"vkAllocateDescriptorSets")? },
            vk_free_descriptor_sets: unsafe { loader.get_device(c"vkFreeDescriptorSets")? },
            vk_update_descriptor_sets: unsafe { loader.get_device(c"vkUpdateDescriptorSets")? },
            vk_cmd_bind_descriptor_sets: unsafe { loader.get_device(c"vkCmdBindDescriptorSets")? },
            vk_get_image_memory_requirements: unsafe { loader.get_device(c"vkGetImageMemoryRequirements")? },
            vk_cmd_pipeline_barrier: unsafe { loader.get_device(c"vkCmdPipelineBarrier")? },
            vk_create_sampler: unsafe { loader.get_device(c"vkCreateSampler")? },
            vk_destroy_sampler: unsafe { loader.get_device(c"vkDestroySampler")? },
            vk_cmd_push_constants: unsafe { loader.get_device(c"vkCmdPushConstants")? },
            vk_create_query_pool: unsafe { loader.get_device(c"vkCreateQueryPool")? },
            vk_destroy_query_pool: unsafe { loader.get_device(c"vkDestroyQueryPool")? },
            vk_get_query_pool_results: unsafe { loader.get_device(c"vkGetQueryPoolResults")? },
            vk_cmd_reset_query_pool: unsafe { loader.get_device(c"vkCmdResetQueryPool")? },
        })
    }
}

type VkGetInstanceProcAddr = unsafe extern "system" fn(instance: *const u8, p_name: *const c_char) -> VkVoidResult;

pub type VkEnumerateInstanceExtensionProperties = unsafe extern "system" fn(p_layer_name: *const c_char, p_property_count: *mut u32, p_properties: *mut VkExtensionProperties) -> VkResult;

pub type VkEnumerateInstanceLayerProperties = unsafe extern "system" fn(p_property_count: *mut u32, p_properties: *mut VkLayerProperties) -> VkResult;

type VkCreateInstance = unsafe extern "system" fn(p_create_info: *const VkInstanceCreateInfo, p_allocator: *const VkAllocationCallbacks, p_instance: *mut VkHandle) -> VkResult;

pub type VkDestroyInstance = unsafe extern "system" fn(instance: *const u8, p_allocator: *const VkAllocationCallbacks);

type VkEnumeratePhysicalDevices = unsafe extern "system" fn(instance: *const u8, p_physical_device_count: *mut u32, p_physical_devices: *mut VkHandle) -> VkResult;

type VkGetPhysicalDeviceProperties = unsafe extern "system" fn(physical_device: *const u8, p_properties: *mut VkPhysicalDeviceProperties);

type VkGetPhysicalDeviceFeatures = unsafe extern "system" fn(physical_device: *const u8, p_properties: *mut VkPhysicalDeviceFeatures);

type VkGetPhysicalDeviceQueueFamilyProperties = unsafe extern "system" fn(physical_device: *const u8, p_queue_family_property_count: *mut u32, p_queue_family_properties: *mut VkQueueFamilyProperties);

type VkCreateDevice = unsafe extern "system" fn(physical_device: *const u8, p_create_info: *const VkDeviceCreateInfo, p_allocator: *const VkAllocationCallbacks, p_device: *mut VkHandle) -> VkResult;

type VkDestroyDevice = unsafe extern "system" fn(device: *const u8, p_allocator: *const VkAllocationCallbacks);

type VkGetDeviceQueue = unsafe extern "system" fn(device: *const u8, queue_family_index: u32, queue_index: u32, p_queue: *mut VkHandle);

type VkEnumerateDeviceExtensionProperties = unsafe extern "system" fn(physical_device: *const u8, p_layer_name: *const c_char, p_property_count: *mut u32, p_properties: *mut VkExtensionProperties) -> VkResult;

type VkCreateImage = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkImageCreateInfo, p_allocator: *const VkAllocationCallbacks, p_image: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyImage = unsafe extern "system" fn(device: *const u8, image: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCreateImageView = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkImageViewCreateInfo, p_allocator: *const VkAllocationCallbacks, p_view: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyImageView = unsafe extern "system" fn(device: *const u8, image_view: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCreateShaderModule = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkShaderModuleCreateInfo, p_allocator: *const VkAllocationCallbacks, p_shader_module: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyShaderModule = unsafe extern "system" fn(device: *const u8, shader_module: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCreatePipelineLayout = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkPipelineLayoutCreateInfo, p_allocator: *const VkAllocationCallbacks, p_shader_module: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyPipelineLayout = unsafe extern "system" fn(device: *const u8, pipeline_layout: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCreateRenderPass = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkRenderPassCreateInfo, p_allocator: *const VkAllocationCallbacks, p_render_pass: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyRenderPass = unsafe extern "system" fn(device: *const u8, render_pass: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCreateGraphicsPipelines = unsafe extern "system" fn(
    device: *const u8,
    pipeline_cache: VkNonDispatchableHandle,
    create_info_count: u32,
    p_create_infos: *const VkGraphicsPipelineCreateInfo,
    p_allocator: *const VkAllocationCallbacks,
    p_pipelines: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroyPipeline = unsafe extern "system" fn(device: *const u8, pipeline: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCreateFramebuffer = unsafe extern "system" fn(device: *const u8, p_create_infos: *const VkFramebufferCreateInfo, p_allocator: *const VkAllocationCallbacks, p_framebuffer: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyFramebuffer = unsafe extern "system" fn(device: *const u8, framebuffer: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCreateCommandPool = unsafe extern "system" fn(device: *const u8, p_create_infos: *const VkCommandPoolCreateInfo, p_allocator: *const VkAllocationCallbacks, p_command_pool: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyCommandPool = unsafe extern "system" fn(device: *const u8, command_pool: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkAllocateCommandBuffers = unsafe extern "system" fn(device: *const u8, p_allocate_infos: *const VkCommandBufferAllocateInfo, p_command_buffers: *mut VkHandle) -> VkResult;
type VkFreeCommandBuffers = unsafe extern "system" fn(device: *const u8, command_pool: VkNonDispatchableHandle, command_buffer_count: u32, p_command_buffers: *const VkHandle);

type VkBeginCommandBuffer = unsafe extern "system" fn(command_buffer: *const u8, p_render_pass_begin: *const VkCommandBufferBeginInfo) -> VkResult;

type VkCmdBeginRenderPass = unsafe extern "system" fn(command_buffer: *const u8, p_begin_info: *const VkRenderPassBeginInfo, contents: VkSubpassContents);

type VkCmdBindPipeline = unsafe extern "system" fn(command_buffer: *const u8, pipeline_bind_point: VkPipelineBindPoint, pipeline: VkNonDispatchableHandle);

type VkCmdSetViewport = unsafe extern "system" fn(command_buffer: *const u8, first_viewport: u32, viewport_count: u32, p_viewports: *const VkViewport);

type VkCmdSetScissor = unsafe extern "system" fn(command_buffer: *const u8, first_scissor: u32, scissor_count: u32, p_scissors: *const VkRect2D);

type VkCmdDraw = unsafe extern "system" fn(command_buffer: *const u8, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32);

type VkCmdEndRenderPass = unsafe extern "system" fn(command_buffer: *const u8);

type VkEndCommandBuffer = unsafe extern "system" fn(command_buffer: *const u8) -> VkResult;

type VkCreateSemaphore = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkSemaphoreCreateInfo, p_allocator: *const VkAllocationCallbacks, p_semaphore: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroySemaphore = unsafe extern "system" fn(device: *const u8, semaphore: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkQueueSubmit = unsafe extern "system" fn(queue: *const u8, submit_count: u32, p_submits: *const VkSubmitInfo, fence: VkNonDispatchableHandle) -> VkResult;

type VkDeviceWaitIdle = unsafe extern "system" fn(device: *const u8) -> VkResult;

type VkQueueWaitIdle = unsafe extern "system" fn(queue: *const u8) -> VkResult;

type VkResetCommandBuffer = unsafe extern "system" fn(command_buffer: *const u8, flags: VkCommandBufferResetFlags) -> VkResult;

type VkCreateFence = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkFenceCreateInfo, p_allocator: *const VkAllocationCallbacks, p_fence: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyFence = unsafe extern "system" fn(device: *const u8, fence: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkWaitForFences = unsafe extern "system" fn(device: *const u8, fence_count: u32, fence: *const VkNonDispatchableHandle, wait_all: VkBool32, timeout: u64) -> VkResult;

type VkResetFences = unsafe extern "system" fn(device: *const u8, fence_count: u32, fence: *const VkNonDispatchableHandle) -> VkResult;

type VkCreateBuffer = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkBufferCreateInfo, p_allocator: *const VkAllocationCallbacks, p_buffer: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyBuffer = unsafe extern "system" fn(device: *const u8, buffer: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkGetBufferMemoryRequirements = unsafe extern "system" fn(device: *const u8, buffer: VkNonDispatchableHandle, p_memory_requirements: *mut VkMemoryRequirements);

type VkGetPhysicalDeviceMemoryProperties = unsafe extern "system" fn(physical_device: *const u8, p_memory_properties: *mut VkPhysicalDeviceMemoryProperties);

type VkAllocateMemory = unsafe extern "system" fn(device: *const u8, p_allocate_info: *const VkMemoryAllocateInfo, p_allocator: *const VkAllocationCallbacks, p_memory: *mut VkNonDispatchableHandle) -> VkResult;

type VkFreeMemory = unsafe extern "system" fn(device: *const u8, memory: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkBindBufferMemory = unsafe extern "system" fn(device: *const u8, buffer: VkNonDispatchableHandle, memory: VkNonDispatchableHandle, memory_offset: VkDeviceSize) -> VkResult;

type VkBindImageMemory = unsafe extern "system" fn(device: *const u8, image: VkNonDispatchableHandle, memory: VkNonDispatchableHandle, memory_offset: VkDeviceSize) -> VkResult;

type VkMapMemory = unsafe extern "system" fn(device: *const u8, memory: VkNonDispatchableHandle, offset: VkDeviceSize, size: VkDeviceSize, flags: VkMemoryMapFlags, pp_data: *mut *mut c_void) -> VkResult;

type VkUnmapMemory = unsafe extern "system" fn(device: *const u8, memory: VkNonDispatchableHandle);

type VkCmdBindVertexBuffers = unsafe extern "system" fn(command_buffer: *const u8, first_binding: u32, binding_count: u32, p_buffers: *const VkNonDispatchableHandle, p_offsets: *const VkDeviceSize);

type VkCmdCopyBuffer = unsafe extern "system" fn(command_buffer: *const u8, src_buffer: VkNonDispatchableHandle, dst_buffer: VkNonDispatchableHandle, region_count: u32, p_regions: *const VkBufferCopy);

type VkCmdCopyBufferToImage =
    unsafe extern "system" fn(command_buffer: *const u8, src_buffer: VkNonDispatchableHandle, dst_image: VkNonDispatchableHandle, dst_image_layout: VkImageLayout, region_count: u32, p_regions: *const VkBufferImageCopy);

type VkCmdBindIndexBuffer = unsafe extern "system" fn(command_buffer: *const u8, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, index_type: VkIndexType);

type VkCmdDrawIndexed = unsafe extern "system" fn(command_buffer: *const u8, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32);

type VkCmdDrawIndexedIndirect = unsafe extern "system" fn(command_buffer: *const u8, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, draw_count: u32, stride: u32);

type VkCreateDescriptorSetLayout = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkDescriptorSetLayoutCreateInfo, p_allocator: *const VkAllocationCallbacks, p_set_layout: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyDescriptorSetLayout = unsafe extern "system" fn(device: *const u8, descriptor_set_layout: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCreateDescriptorPool = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkDescriptorPoolCreateInfo, p_allocator: *const VkAllocationCallbacks, p_descriptor_pool: *mut VkNonDispatchableHandle) -> VkResult;

type VkResetDescriptorPool = unsafe extern "system" fn(device: *const u8, descriptor_pool: VkNonDispatchableHandle, flags: VkDescriptorPoolResetFlags) -> VkResult;

type VkDestroyDescriptorPool = unsafe extern "system" fn(device: *const u8, descriptor_pool: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkAllocateDescriptorSets = unsafe extern "system" fn(device: *const u8, p_allocate_info: *const VkDescriptorSetAllocateInfo, p_descriptor_sets: *mut VkNonDispatchableHandle) -> VkResult;

type VkFreeDescriptorSets = unsafe extern "system" fn(device: *const u8, descriptor_pool: VkNonDispatchableHandle, descriptor_set_count: u32, p_descriptor_sets: *const VkNonDispatchableHandle) -> VkResult;

type VkUpdateDescriptorSets = unsafe extern "system" fn(device: *const u8, descriptor_write_count: u32, p_descriptor_writes: *const VkWriteDescriptorSet, descriptor_copy_count: u32, p_descriptor_copies: *const VkCopyDescriptorSet);

type VkCmdBindDescriptorSets = unsafe extern "system" fn(
    command_buffer: *const u8,
    pipeline_bind_point: VkPipelineBindPoint,
    layout: VkNonDispatchableHandle,
    first_set: u32,
    descriptor_set_count: u32,
    p_descriptor_sets: *const VkNonDispatchableHandle,
    dynamic_offset_count: u32,
    p_dynamic_offsets: *const u32,
);

type VkGetImageMemoryRequirements = unsafe extern "system" fn(device: *const u8, image: VkNonDispatchableHandle, p_memory_requirements: *mut VkMemoryRequirements);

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
    p_image_memory_barriers: *const VkImageMemoryBarrier,
);

type VkCreateSampler = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkSamplerCreateInfo, p_allocator: *const VkAllocationCallbacks, p_sampler: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroySampler = unsafe extern "system" fn(device: *const u8, sampler: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkCmdPushConstants = unsafe extern "system" fn(command_buffer: *const u8, layout: VkNonDispatchableHandle, stage_flags: VkShaderStageFlags, offset: u32, size: u32, p_values: *const c_void);

type VkCreateQueryPool = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkQueryPoolCreateInfo, p_allocator: *const VkAllocationCallbacks, p_query_pool: *mut VkNonDispatchableHandle) -> VkResult;

type VkDestroyQueryPool = unsafe extern "system" fn(device: *const u8, query_pool: VkNonDispatchableHandle, p_allocator: *const VkAllocationCallbacks);

type VkGetQueryPoolResults =
    unsafe extern "system" fn(device: *const u8, query_pool: VkNonDispatchableHandle, first_query: u32, query_count: u32, data_size: usize, p_data: *mut c_void, stride: VkDeviceSize, flags: VkQueryResultFlags) -> VkResult;

type VkCmdResetQueryPool = unsafe extern "system" fn(command_buffer: *const u8, query_pool: VkNonDispatchableHandle, first_query: u32, query_count: u32);

// SAFETY (tous les appels de ce bloc) : chaque fonction vient de `new`, avec sa signature, et la bibliothèque reste
// chargée tant que `VkVulkan` existe. Les pointeurs viennent de références ou de slices valides pendant l'appel. La
// validité des handles et l'ordre des appels sont garantis par l'appelant : voir `# Safety` sur chaque fonction.
impl VkVulkan10 {
    /// Charge une fonction absente de la bibliothèque, comme celles des extensions.
    ///
    /// # Safety
    /// `instance` est nulle ou valide, et `T` est la signature exacte de `name`.
    pub(crate) unsafe fn vk_get_instance_proc<T: Copy>(&self, instance: &VkHandle, name: &'static CStr) -> Result<T, VkLoadError> {
        const { assert!(size_of::<T>() == size_of::<unsafe extern "system" fn()>(), "T doit être un pointeur de fonction") };

        // SAFETY: l'appelant garantit `instance`.
        let function = unsafe { self.vk_get_instance_proc_addr(instance, name) }.ok_or(VkLoadError::Command { name })?;

        // SAFETY: les tailles sont égales, et l'appelant garantit la signature.
        Ok(unsafe { std::mem::transmute_copy(&function) })
    }

    /// # Safety
    /// `instance` est nulle ou valide. La fonction renvoyée doit être convertie vers sa vraie signature avant d'être appelée.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_instance_proc_addr(&self, instance: &VkHandle, name: &CStr) -> VkVoidResult {
        unsafe { (self.vk_get_instance_proc_addr)(instance.raw_ptr(), name.as_ptr()) }
    }

    pub fn vk_enumerate_instance_extension_properties(&self) -> Result<Vec<VkExtensionProperties>, VkResult> {
        two_step_call(|count, data| unsafe { (self.vk_enumerate_instance_extension_properties)(ptr::null(), count, data) })
    }

    pub fn vk_enumerate_instance_layer_properties(&self) -> Result<Vec<VkLayerProperties>, VkResult> {
        two_step_call(|count, data| unsafe { (self.vk_enumerate_instance_layer_properties)(count, data) })
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateInstance.html>"]
    /// # Safety
    /// Les pointeurs que contient `p_create_info` sont valides pendant l'appel. Une fonction de rappel chaînée respecte la signature et les règles de Vulkan.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_instance(&self, p_create_info: &VkInstanceCreateInfo, p_instance: &mut VkHandle) -> VkResult {
        unsafe { (self.vk_create_instance)(p_create_info, ptr::null(), p_instance) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyInstance.html>"]
    /// # Safety
    /// `instance` n'a pas encore été détruite, et tout ce qui a été créé avec elle l'est déjà.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_instance(&self, instance: &VkHandle) {
        unsafe { (self.vk_destroy_instance)(instance.raw_ptr(), ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkEnumeratePhysicalDevices.html>"]
    /// # Safety
    /// `instance` est valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_enumerate_physical_devices(&self, instance: &VkHandle) -> Result<Vec<VkHandle>, VkResult> {
        two_step_call(|count, data| unsafe { (self.vk_enumerate_physical_devices)(instance.raw_ptr(), count, data) })
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceProperties.html>"]
    /// # Safety
    /// `physical_device` vient d'une instance encore valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_physical_device_properties(&self, physical_device: &VkHandle, physical_device_properties: &mut VkPhysicalDeviceProperties) {
        unsafe { (self.vk_get_physical_device_properties)(physical_device.raw_ptr(), physical_device_properties) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceFeatures.html>"]
    /// # Safety
    /// `physical_device` vient d'une instance encore valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_physical_device_features(&self, physical_device: &VkHandle, physical_device_features: &mut VkPhysicalDeviceFeatures) {
        unsafe { (self.vk_get_physical_device_features)(physical_device.raw_ptr(), physical_device_features) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceQueueFamilyProperties.html>"]
    /// # Safety
    /// `physical_device` vient d'une instance encore valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_physical_device_queue_family_properties(&self, physical_device: &VkHandle) -> Vec<VkQueueFamilyProperties> {
        two_step_call_void(|count, data| unsafe { (self.vk_get_physical_device_queue_family_properties)(physical_device.raw_ptr(), count, data) })
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateDevice.html>"]
    /// # Safety
    /// Les queues, les extensions et les fonctionnalités de `p_create_info` sont proposées par `physical_device`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_device(&self, physical_device: &VkHandle, p_create_info: &VkDeviceCreateInfo, p_device: &mut VkHandle) -> VkResult {
        unsafe { (self.vk_create_device)(physical_device.raw_ptr(), p_create_info, ptr::null(), p_device) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyDevice.html>"]
    /// # Safety
    /// `device` n'a pas encore été détruit, tout ce qui a été créé avec lui l'est déjà, et le GPU a fini son travail.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_device(&self, device: &VkHandle) {
        unsafe { (self.vk_destroy_device)(device.raw_ptr(), ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetDeviceQueue.html>"]
    /// # Safety
    /// `queue_family_index` et `queue_index` désignent une queue demandée à la création de `device`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_device_queue(&self, device: &VkHandle, queue_family_index: u32, queue_index: u32, p_queue: &mut VkHandle) {
        unsafe { (self.vk_get_device_queue)(device.raw_ptr(), queue_family_index, queue_index, p_queue) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkEnumerateDeviceExtensionProperties.html>"]
    /// # Safety
    /// `physical_device` vient d'une instance encore valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_enumerate_device_extension_properties(&self, physical_device: &VkHandle) -> Result<Vec<VkExtensionProperties>, VkResult> {
        two_step_call(|count, data| unsafe { (self.vk_enumerate_device_extension_properties)(physical_device.raw_ptr(), ptr::null(), count, data) })
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateImage.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_info`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_image(&self, device: &VkHandle, p_create_info: &VkImageCreateInfo, p_image: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_image)(device.raw_ptr(), p_create_info, ptr::null(), p_image) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyImage.html>"]
    /// # Safety
    /// `image` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_image(&self, device: &VkHandle, image: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_image)(device.raw_ptr(), image, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateImageView.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_info`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_image_view(&self, device: &VkHandle, p_create_info: &VkImageViewCreateInfo, p_image_view: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_image_view)(device.raw_ptr(), p_create_info, ptr::null(), p_image_view) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyImageView.html>"]
    /// # Safety
    /// `image_view` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_image_view(&self, device: &VkHandle, image_view: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_image_view)(device.raw_ptr(), image_view, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateShaderModule.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_info`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_shader_module(&self, device: &VkHandle, p_create_info: &VkShaderModuleCreateInfo, p_shader_module: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_shader_module)(device.raw_ptr(), p_create_info, ptr::null(), p_shader_module) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyShaderModule.html>"]
    /// # Safety
    /// `shader_module` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_shader_module(&self, device: &VkHandle, shader_module: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_shader_module)(device.raw_ptr(), shader_module, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreatePipelineLayout.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_info`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_pipeline_layout(&self, device: &VkHandle, p_create_info: &VkPipelineLayoutCreateInfo, p_pipeline_layout: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_pipeline_layout)(device.raw_ptr(), p_create_info, ptr::null(), p_pipeline_layout) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyPipelineLayout.html>"]
    /// # Safety
    /// `pipeline_layout` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_pipeline_layout(&self, device: &VkHandle, pipeline_layout: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_pipeline_layout)(device.raw_ptr(), pipeline_layout, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateRenderPass.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_info`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_render_pass(&self, device: &VkHandle, p_create_info: &VkRenderPassCreateInfo, p_render_pass: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_render_pass)(device.raw_ptr(), p_create_info, ptr::null(), p_render_pass) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyRenderPass.html>"]
    /// # Safety
    /// `render_pass` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_render_pass(&self, device: &VkHandle, render_pass: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_render_pass)(device.raw_ptr(), render_pass, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateGraphicsPipelines.html>"]
    ///
    /// `pipeline_cache` évite de recompiler des pipelines déjà vus. Un handle nul s'en passe.
    ///
    /// En cas d'erreur, les pipelines déjà créés restent à détruire. Les autres valent un handle nul.
    ///
    /// # Panics
    /// Si `p_pipelines` n'a pas une place par pipeline demandé : Vulkan écrirait au-delà de la slice.
    ///
    /// # Safety
    /// `pipeline_cache` est nul ou vient de `device`. Le layout, les shaders et les adresses que contient chaque `VkGraphicsPipelineCreateInfo` sont valides pendant l'appel.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_graphics_pipelines(&self, device: &VkHandle, pipeline_cache: VkNonDispatchableHandle, p_create_infos: &[VkGraphicsPipelineCreateInfo], p_pipelines: &mut [VkNonDispatchableHandle]) -> VkResult {
        assert_eq!(p_pipelines.len(), p_create_infos.len(), "il faut une place par pipeline");
        unsafe { (self.vk_create_graphics_pipelines)(device.raw_ptr(), pipeline_cache, p_create_infos.len() as _, p_create_infos.as_ptr(), ptr::null(), p_pipelines.as_mut_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyPipeline.html>"]
    /// # Safety
    /// `pipeline` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_pipeline(&self, device: &VkHandle, pipeline: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_pipeline)(device.raw_ptr(), pipeline, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateFramebuffer.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_infos`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_framebuffer(&self, device: &VkHandle, p_create_infos: &VkFramebufferCreateInfo, p_framebuffer: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_framebuffer)(device.raw_ptr(), p_create_infos, ptr::null(), p_framebuffer) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyFramebuffer.html>"]
    /// # Safety
    /// `framebuffer` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_framebuffer(&self, device: &VkHandle, framebuffer: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_framebuffer)(device.raw_ptr(), framebuffer, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateCommandPool.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_infos`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_command_pool(&self, device: &VkHandle, p_create_infos: &VkCommandPoolCreateInfo, p_command_pool: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_command_pool)(device.raw_ptr(), p_create_infos, ptr::null(), p_command_pool) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyCommandPool.html>"]
    /// # Safety
    /// `command_pool` vient de `device` et n'a pas encore été détruit. Ses command buffers sont libérés avec lui : le GPU n'en exécute plus aucun.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_command_pool(&self, device: &VkHandle, command_pool: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_command_pool)(device.raw_ptr(), command_pool, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkAllocateCommandBuffers.html>"]
    ///
    /// # Panics
    /// Si `p_command_buffers` n'a pas `command_buffer_count` places : Vulkan écrirait au-delà de la slice.
    ///
    /// # Safety
    /// Le command pool de `p_allocate_infos` vient de `device`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_allocate_command_buffers(&self, device: &VkHandle, p_allocate_infos: &VkCommandBufferAllocateInfo, p_command_buffers: &mut [VkHandle]) -> VkResult {
        assert_eq!(p_command_buffers.len(), p_allocate_infos.command_buffer_count as usize, "il faut une place par command buffer");
        unsafe { (self.vk_allocate_command_buffers)(device.raw_ptr(), p_allocate_infos, p_command_buffers.as_mut_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkFreeCommandBuffers.html>"]
    /// # Safety
    /// Les command buffers viennent de `command_pool`, et aucun autre thread ne se sert de ce pool. Le GPU n'en exécute plus aucun.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_free_command_buffers(&self, device: &VkHandle, command_pool: VkNonDispatchableHandle, p_command_buffers: &[VkHandle]) {
        unsafe { (self.vk_free_command_buffers)(device.raw_ptr(), command_pool, p_command_buffers.len() as _, p_command_buffers.as_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkBeginCommandBuffer.html>"]
    /// # Safety
    /// `command_buffer` n'est ni en cours d'enregistrement, ni utilisé par le GPU. S'il a déjà servi, son pool doit permettre de le réinitialiser.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_begin_command_buffer(&self, command_buffer: &VkHandle, p_begin_info: &VkCommandBufferBeginInfo) -> VkResult {
        unsafe { (self.vk_begin_command_buffer)(command_buffer.raw_ptr(), p_begin_info) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBeginRenderPass.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_begin_render_pass(&self, command_buffer: &VkHandle, p_begin_info: &VkRenderPassBeginInfo, contents: VkSubpassContents) {
        unsafe { (self.vk_cmd_begin_render_pass)(command_buffer.raw_ptr(), p_begin_info, contents) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBindPipeline.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_bind_pipeline(&self, command_buffer: &VkHandle, pipeline_bind_point: VkPipelineBindPoint, pipeline: VkNonDispatchableHandle) {
        unsafe { (self.vk_cmd_bind_pipeline)(command_buffer.raw_ptr(), pipeline_bind_point, pipeline) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetViewport.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_set_viewport(&self, command_buffer: &VkHandle, first_viewport: u32, p_viewports: &[VkViewport]) {
        unsafe { (self.vk_cmd_set_viewport)(command_buffer.raw_ptr(), first_viewport, p_viewports.len() as _, p_viewports.as_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetScissor.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_set_scissor(&self, command_buffer: &VkHandle, first_scissor: u32, p_scissors: &[VkRect2D]) {
        unsafe { (self.vk_cmd_set_scissor)(command_buffer.raw_ptr(), first_scissor, p_scissors.len() as _, p_scissors.as_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDraw.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement, dans un rendu, avec un pipeline et tout ce qu'il lit : buffers, descriptor sets, états dynamiques. Les indices et les sommets lus sont dans leurs buffers.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_draw(&self, command_buffer: &VkHandle, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) {
        unsafe { (self.vk_cmd_draw)(command_buffer.raw_ptr(), vertex_count, instance_count, first_vertex, first_instance) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdEndRenderPass.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement, dans un render pass.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_end_render_pass(&self, command_buffer: &VkHandle) {
        unsafe { (self.vk_cmd_end_render_pass)(command_buffer.raw_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkEndCommandBuffer.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement, hors de tout rendu.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_end_command_buffer(&self, command_buffer: &VkHandle) -> VkResult {
        unsafe { (self.vk_end_command_buffer)(command_buffer.raw_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateSemaphore.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_infos`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_semaphore(&self, device: &VkHandle, p_create_infos: &VkSemaphoreCreateInfo, p_semaphore: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_semaphore)(device.raw_ptr(), p_create_infos, ptr::null(), p_semaphore) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroySemaphore.html>"]
    /// # Safety
    /// `semaphore` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_semaphore(&self, device: &VkHandle, semaphore: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_semaphore)(device.raw_ptr(), semaphore, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkQueueSubmit.html>"]
    /// # Safety
    /// Les command buffers sont enregistrés. Avec les objets qu'ils utilisent, les sémaphores et `fence`, ils existent jusqu'à ce que le GPU ait fini. `fence` est nulle, ou non signalée et inutilisée.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_queue_submit(&self, queue: &VkHandle, p_submit_infos: &[VkSubmitInfo], fence: VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_queue_submit)(queue.raw_ptr(), p_submit_infos.len() as _, p_submit_infos.as_ptr(), fence) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDeviceWaitIdle.html>"]
    /// # Safety
    /// Aucun autre thread ne se sert des queues de `device` pendant l'appel.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_device_wait_idle(&self, device: &VkHandle) -> VkResult {
        unsafe { (self.vk_device_wait_idle)(device.raw_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkQueueWaitIdle.html>"]
    /// # Safety
    /// Aucun autre thread ne se sert de `queue` pendant l'appel.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_queue_wait_idle(&self, queue: &VkHandle) -> VkResult {
        unsafe { (self.vk_queue_wait_idle)(queue.raw_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkResetCommandBuffer.html>"]
    /// # Safety
    /// Le GPU n'exécute plus `command_buffer`, et son pool permet de le réinitialiser.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_reset_command_buffer(&self, command_buffer: &VkHandle, flags: VkCommandBufferResetFlags) -> VkResult {
        unsafe { (self.vk_reset_command_buffer)(command_buffer.raw_ptr(), flags) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateFence.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_infos`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_fence(&self, device: &VkHandle, p_create_infos: &VkFenceCreateInfo, p_fence: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_fence)(device.raw_ptr(), p_create_infos, ptr::null(), p_fence) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyFence.html>"]
    /// # Safety
    /// `fence` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_fence(&self, device: &VkHandle, fence: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_fence)(device.raw_ptr(), fence, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkWaitForFences.html>"]
    /// # Safety
    /// Les fences viennent de `device`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_wait_for_fences(&self, device: &VkHandle, fences: &[VkNonDispatchableHandle], wait_all: VkBool32, timeout: u64) -> VkResult {
        unsafe { (self.vk_wait_for_fences)(device.raw_ptr(), fences.len() as _, fences.as_ptr(), wait_all, timeout) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkResetFences.html>"]
    /// # Safety
    /// Les fences viennent de `device`, et aucune n'est attendue par un travail encore soumis au GPU.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_reset_fences(&self, device: &VkHandle, fences: &[VkNonDispatchableHandle]) -> VkResult {
        unsafe { (self.vk_reset_fences)(device.raw_ptr(), fences.len() as _, fences.as_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateBuffer.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_infos`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_buffer(&self, device: &VkHandle, p_create_infos: &VkBufferCreateInfo, p_buffer: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_buffer)(device.raw_ptr(), p_create_infos, ptr::null(), p_buffer) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyBuffer.html>"]
    /// # Safety
    /// `buffer` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_buffer(&self, device: &VkHandle, buffer: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_buffer)(device.raw_ptr(), buffer, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetBufferMemoryRequirements.html>"]
    /// # Safety
    /// `buffer` vient de `device`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_buffer_memory_requirements(&self, device: &VkHandle, buffer: VkNonDispatchableHandle, p_memory_requirements: &mut VkMemoryRequirements) {
        unsafe {
            (self.vk_get_buffer_memory_requirements)(device.raw_ptr(), buffer, p_memory_requirements);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceMemoryProperties.html>"]
    /// # Safety
    /// `physical_device` vient d'une instance encore valide.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_physical_device_memory_properties(&self, physical_device: &VkHandle, p_memory_properties: &mut VkPhysicalDeviceMemoryProperties) {
        unsafe { (self.vk_get_physical_device_memory_properties)(physical_device.raw_ptr(), p_memory_properties) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkAllocateMemory.html>"]
    /// # Safety
    /// `memory_type_index` est un des types de mémoire du GPU.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_allocate_memory(&self, device: &VkHandle, p_allocate_infos: &VkMemoryAllocateInfo, p_device_memory: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_allocate_memory)(device.raw_ptr(), p_allocate_infos, ptr::null(), p_device_memory) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkFreeMemory.html>"]
    /// # Safety
    /// `memory` vient de `device` et n'a pas encore été libérée. Le GPU ne lit ni n'écrit plus les ressources associées, et l'adresse donnée par `vk_map_memory` ne sert plus.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_free_memory(&self, device: &VkHandle, memory: VkNonDispatchableHandle) {
        unsafe { (self.vk_free_memory)(device.raw_ptr(), memory, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkBindBufferMemory.html>"]
    /// # Safety
    /// `buffer` n'a pas encore de mémoire. `memory` a un type accepté par `buffer`, et assez de place à partir de `offset`, qui respecte l'alignement demandé.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_bind_buffer_memory(&self, device: &VkHandle, buffer: VkNonDispatchableHandle, memory: VkNonDispatchableHandle, offset: VkDeviceSize) -> VkResult {
        unsafe { (self.vk_bind_buffer_memory)(device.raw_ptr(), buffer, memory, offset) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkBindImageMemory.html>"]
    /// # Safety
    /// `image` n'a pas encore de mémoire. `memory` a un type accepté par `image`, et assez de place à partir de `offset`, qui respecte l'alignement demandé.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_bind_image_memory(&self, device: &VkHandle, image: VkNonDispatchableHandle, memory: VkNonDispatchableHandle, offset: VkDeviceSize) -> VkResult {
        unsafe { (self.vk_bind_image_memory)(device.raw_ptr(), image, memory, offset) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkMapMemory.html>"]
    /// # Safety
    /// `memory` est `HOST_VISIBLE`, pas encore mappée, et contient `size` octets à partir de `offset`. L'adresse reçue ne sert que dans cet intervalle, et jusqu'à `vk_unmap_memory`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_map_memory(&self, device: &VkHandle, memory: VkNonDispatchableHandle, offset: VkDeviceSize, size: VkDeviceSize, flags: VkMemoryMapFlags, pp_data: &mut *mut c_void) -> VkResult {
        unsafe { (self.vk_map_memory)(device.raw_ptr(), memory, offset, size, flags, pp_data) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkUnmapMemory.html>"]
    /// # Safety
    /// `memory` est mappée. L'adresse donnée par `vk_map_memory` ne sert plus ensuite.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_unmap_memory(&self, device: &VkHandle, memory: VkNonDispatchableHandle) {
        unsafe {
            (self.vk_unmap_memory)(device.raw_ptr(), memory);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBindVertexBuffers.html>"]
    ///
    /// # Panics
    /// Si les deux slices n'ont pas la même longueur : Vulkan lirait au-delà de la plus courte.
    ///
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_bind_vertex_buffers(&self, command_buffer: &VkHandle, first_binding: u32, p_buffers: &[VkNonDispatchableHandle], p_offsets: &[VkDeviceSize]) {
        assert_eq!(p_buffers.len(), p_offsets.len(), "il faut un offset par vertex buffer");
        unsafe {
            (self.vk_cmd_bind_vertex_buffers)(command_buffer.raw_ptr(), first_binding, p_buffers.len() as _, p_buffers.as_ptr(), p_offsets.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyBuffer.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_copy_buffer(&self, command_buffer: &VkHandle, src_buffer: VkNonDispatchableHandle, dst_buffer: VkNonDispatchableHandle, p_regions: &[VkBufferCopy]) {
        unsafe {
            (self.vk_cmd_copy_buffer)(command_buffer.raw_ptr(), src_buffer, dst_buffer, p_regions.len() as _, p_regions.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdCopyBufferToImage.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_copy_buffer_to_image(&self, command_buffer: &VkHandle, src_buffer: VkNonDispatchableHandle, dst_image: VkNonDispatchableHandle, dst_image_layout: VkImageLayout, p_regions: &[VkBufferImageCopy]) {
        unsafe {
            (self.vk_cmd_copy_buffer_to_image)(command_buffer.raw_ptr(), src_buffer, dst_image, dst_image_layout, p_regions.len() as _, p_regions.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBindIndexBuffer.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_bind_index_buffer(&self, command_buffer: &VkHandle, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, index_type: VkIndexType) {
        unsafe {
            (self.vk_cmd_bind_index_buffer)(command_buffer.raw_ptr(), buffer, offset, index_type);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDrawIndexed.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement, dans un rendu, avec un pipeline et tout ce qu'il lit : buffers, descriptor sets, états dynamiques. Les indices et les sommets lus sont dans leurs buffers.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_draw_indexed(&self, command_buffer: &VkHandle, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32) {
        unsafe {
            (self.vk_cmd_draw_indexed)(command_buffer.raw_ptr(), index_count, instance_count, first_index, vertex_offset, first_instance);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDrawIndexedIndirect.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement, dans un rendu, avec un pipeline et tout ce qu'il lit : buffers, descriptor sets, états dynamiques. Les indices et les sommets lus sont dans leurs buffers.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_draw_indexed_indirect(&self, command_buffer: &VkHandle, buffer: VkNonDispatchableHandle, offset: VkDeviceSize, draw_count: u32, stride: u32) {
        unsafe {
            (self.vk_cmd_draw_indexed_indirect)(command_buffer.raw_ptr(), buffer, offset, draw_count, stride);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateDescriptorSetLayout.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_info`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_descriptor_set_layout(&self, device: &VkHandle, p_create_info: &VkDescriptorSetLayoutCreateInfo, p_set_layout: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_descriptor_set_layout)(device.raw_ptr(), p_create_info, ptr::null(), p_set_layout) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyDescriptorSetLayout.html>"]
    /// # Safety
    /// `descriptor_set_layout` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_descriptor_set_layout(&self, device: &VkHandle, descriptor_set_layout: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_descriptor_set_layout)(device.raw_ptr(), descriptor_set_layout, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateDescriptorPool.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_info`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_descriptor_pool(&self, device: &VkHandle, p_create_info: &VkDescriptorPoolCreateInfo, p_descriptor_pool: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_descriptor_pool)(device.raw_ptr(), p_create_info, ptr::null(), p_descriptor_pool) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkResetDescriptorPool.html>"]
    /// # Safety
    /// `descriptor_pool` vient de `device`. Tous ses descriptor sets sont libérés : le GPU n'en lit plus aucun.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_reset_descriptor_pool(&self, device: &VkHandle, descriptor_pool: VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_reset_descriptor_pool)(device.raw_ptr(), descriptor_pool, VkDescriptorPoolResetFlags::empty()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyDescriptorPool.html>"]
    /// # Safety
    /// `descriptor_pool` vient de `device` et n'a pas encore été détruit. Ses descriptor sets sont libérés avec lui : le GPU n'en lit plus aucun.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_descriptor_pool(&self, device: &VkHandle, descriptor_pool: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_descriptor_pool)(device.raw_ptr(), descriptor_pool, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkAllocateDescriptorSets.html>"]
    ///
    /// # Panics
    /// Si `p_descriptor_sets` n'a pas une place par layout demandé : Vulkan écrirait au-delà de la slice.
    ///
    /// # Safety
    /// Le descriptor pool et les layouts de `p_allocate_infos` viennent de `device`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_allocate_descriptor_sets(&self, device: &VkHandle, p_allocate_infos: &VkDescriptorSetAllocateInfo, p_descriptor_sets: &mut [VkNonDispatchableHandle]) -> VkResult {
        assert_eq!(p_descriptor_sets.len(), p_allocate_infos.descriptor_set_count() as usize, "il faut une place par descriptor set");
        unsafe { (self.vk_allocate_descriptor_sets)(device.raw_ptr(), p_allocate_infos, p_descriptor_sets.as_mut_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkFreeDescriptorSets.html>"]
    /// # Safety
    /// Les descriptor sets viennent de `descriptor_pool`, créé avec le flag `FREE_DESCRIPTOR_SET`. Le GPU n'en lit plus aucun.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_free_descriptor_sets(&self, device: &VkHandle, descriptor_pool: VkNonDispatchableHandle, p_descriptor_sets: &[VkNonDispatchableHandle]) -> VkResult {
        unsafe { (self.vk_free_descriptor_sets)(device.raw_ptr(), descriptor_pool, p_descriptor_sets.len() as _, p_descriptor_sets.as_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkUpdateDescriptorSets.html>"]
    /// # Safety
    /// Les descriptor sets, les buffers et les images cités existent. Le GPU ne lit pas les descripteurs modifiés, sauf avec `UPDATE_AFTER_BIND`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_update_descriptor_sets(&self, device: &VkHandle, p_descriptor_writes: &[VkWriteDescriptorSet], p_descriptor_copies: &[VkCopyDescriptorSet]) {
        unsafe {
            (self.vk_update_descriptor_sets)(device.raw_ptr(), p_descriptor_writes.len() as _, p_descriptor_writes.as_ptr(), p_descriptor_copies.len() as _, p_descriptor_copies.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBindDescriptorSets.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_bind_descriptor_sets(
        &self,
        command_buffer: &VkHandle,
        pipeline_bind_point: VkPipelineBindPoint,
        layout: VkNonDispatchableHandle,
        first_set: u32,
        p_descriptor_sets: &[VkNonDispatchableHandle],
        p_dynamic_offsets: &[u32],
    ) {
        unsafe {
            (self.vk_cmd_bind_descriptor_sets)(command_buffer.raw_ptr(), pipeline_bind_point, layout, first_set, p_descriptor_sets.len() as _, p_descriptor_sets.as_ptr(), p_dynamic_offsets.len() as _, p_dynamic_offsets.as_ptr());
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetImageMemoryRequirements.html>"]
    /// # Safety
    /// `image` vient de `device`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_get_image_memory_requirements(&self, device: &VkHandle, image: VkNonDispatchableHandle, p_memory_requirements: &mut VkMemoryRequirements) {
        unsafe {
            (self.vk_get_image_memory_requirements)(device.raw_ptr(), image, p_memory_requirements);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdPipelineBarrier.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    #[allow(clippy::too_many_arguments)] // ceux de Vulkan
    pub unsafe fn vk_cmd_pipeline_barrier(
        &self,
        command_buffer: &VkHandle,
        src_stage_mask: VkPipelineStageFlags,
        dst_stage_mask: VkPipelineStageFlags,
        dependency_flags: VkDependencyFlags,
        p_memory_barriers: &[VkMemoryBarrier],
        p_buffer_memory_barriers: &[VkBufferMemoryBarrier],
        p_image_memory_barriers: &[VkImageMemoryBarrier],
    ) {
        unsafe {
            (self.vk_cmd_pipeline_barrier)(
                command_buffer.raw_ptr(),
                src_stage_mask,
                dst_stage_mask,
                dependency_flags,
                p_memory_barriers.len() as _,
                p_memory_barriers.as_ptr(),
                p_buffer_memory_barriers.len() as _,
                p_buffer_memory_barriers.as_ptr(),
                p_image_memory_barriers.len() as _,
                p_image_memory_barriers.as_ptr(),
            );
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateSampler.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_infos`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_sampler(&self, device: &VkHandle, p_create_infos: &VkSamplerCreateInfo, p_sampler: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_sampler)(device.raw_ptr(), p_create_infos, ptr::null(), p_sampler) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroySampler.html>"]
    /// # Safety
    /// `sampler` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_sampler(&self, device: &VkHandle, sampler: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_sampler)(device.raw_ptr(), sampler, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdPushConstants.html>"]
    /// # Safety
    /// `p_values` doit viser au moins `size` octets lisibles pendant l'appel.
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_push_constants(&self, command_buffer: &VkHandle, layout: VkNonDispatchableHandle, stage_flags: VkShaderStageFlags, offset: u32, size: u32, p_values: *const c_void) {
        unsafe {
            (self.vk_cmd_push_constants)(command_buffer.raw_ptr(), layout, stage_flags, offset, size, p_values);
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateQueryPool.html>"]
    /// # Safety
    /// `device` est valide, comme les handles et les adresses que contient `p_create_info`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_create_query_pool(&self, device: &VkHandle, p_create_info: &VkQueryPoolCreateInfo, p_query_pool: &mut VkNonDispatchableHandle) -> VkResult {
        unsafe { (self.vk_create_query_pool)(device.raw_ptr(), p_create_info, ptr::null(), p_query_pool) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyQueryPool.html>"]
    /// # Safety
    /// `query_pool` vient de `device` et n'a pas encore été détruit. Plus rien ne s'en sert, GPU compris.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_destroy_query_pool(&self, device: &VkHandle, query_pool: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_query_pool)(device.raw_ptr(), query_pool, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetQueryPoolResults.html>"]
    /// # Safety
    /// `p_data` doit viser au moins `data_size` octets, accessibles en écriture pendant l'appel.
    /// `query_pool` vient de `device`, et contient les requêtes demandées.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    #[allow(clippy::too_many_arguments)] // ceux de Vulkan
    pub unsafe fn vk_get_query_pool_results(
        &self,
        device: &VkHandle,
        query_pool: VkNonDispatchableHandle,
        first_query: u32,
        query_count: u32,
        data_size: usize,
        p_data: *mut c_void,
        stride: VkDeviceSize,
        flags: VkQueryResultFlags,
    ) -> VkResult {
        unsafe { (self.vk_get_query_pool_results)(device.raw_ptr(), query_pool, first_query, query_count, data_size, p_data, stride, flags) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdResetQueryPool.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_reset_query_pool(&self, command_buffer: &VkHandle, query_pool: VkNonDispatchableHandle, first_query: u32, query_count: u32) {
        unsafe {
            (self.vk_cmd_reset_query_pool)(command_buffer.raw_ptr(), query_pool, first_query, query_count);
        }
    }
}
