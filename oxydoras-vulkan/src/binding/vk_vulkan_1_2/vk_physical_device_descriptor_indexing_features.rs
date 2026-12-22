use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceDescriptorIndexingFeatures {
    pub s_type: VkInfoStructureType,
    pub p_next: *mut c_void,
    pub shader_input_attachment_array_dynamic_indexing: VkBool32,
    pub shader_uniform_texel_buffer_array_dynamic_indexing: VkBool32,
    pub shader_storage_texel_buffer_array_dynamic_indexing: VkBool32,
    pub shader_uniform_buffer_array_non_uniform_indexing: VkBool32,
    pub shader_sampled_image_array_non_uniform_indexing: VkBool32,
    pub shader_storage_buffer_array_non_uniform_indexing: VkBool32,
    pub shader_storage_image_array_non_uniform_indexing: VkBool32,
    pub shader_input_attachment_array_non_uniform_indexing: VkBool32,
    pub shader_uniform_texel_buffer_array_non_uniform_indexing: VkBool32,
    pub shader_storage_texel_buffer_array_non_uniform_indexing: VkBool32,
    pub descriptor_binding_uniform_buffer_update_after_bind: VkBool32,
    pub descriptor_binding_sampled_image_update_after_bind: VkBool32,
    pub descriptor_binding_storage_image_update_after_bind: VkBool32,
    pub descriptor_binding_storage_buffer_update_after_bind: VkBool32,
    pub descriptor_binding_uniform_texel_buffer_update_after_bind: VkBool32,
    pub descriptor_binding_storage_texel_buffer_update_after_bind: VkBool32,
    pub descriptor_binding_update_unused_while_pending: VkBool32,
    pub descriptor_binding_partially_bound: VkBool32,
    pub descriptor_binding_variable_descriptor_count: VkBool32,
    pub runtime_descriptor_array: VkBool32,
}

impl Default for VkPhysicalDeviceDescriptorIndexingFeatures {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_FEATURES,
            p_next: std::ptr::null_mut(),
            shader_input_attachment_array_dynamic_indexing: VkBool32::VK_FALSE,
            shader_uniform_texel_buffer_array_dynamic_indexing: VkBool32::VK_FALSE,
            shader_storage_texel_buffer_array_dynamic_indexing: VkBool32::VK_FALSE,
            shader_uniform_buffer_array_non_uniform_indexing: VkBool32::VK_FALSE,
            shader_sampled_image_array_non_uniform_indexing: VkBool32::VK_FALSE,
            shader_storage_buffer_array_non_uniform_indexing: VkBool32::VK_FALSE,
            shader_storage_image_array_non_uniform_indexing: VkBool32::VK_FALSE,
            shader_input_attachment_array_non_uniform_indexing: VkBool32::VK_FALSE,
            shader_uniform_texel_buffer_array_non_uniform_indexing: VkBool32::VK_FALSE,
            shader_storage_texel_buffer_array_non_uniform_indexing: VkBool32::VK_FALSE,
            descriptor_binding_uniform_buffer_update_after_bind: VkBool32::VK_FALSE,
            descriptor_binding_sampled_image_update_after_bind: VkBool32::VK_FALSE,
            descriptor_binding_storage_image_update_after_bind: VkBool32::VK_FALSE,
            descriptor_binding_storage_buffer_update_after_bind: VkBool32::VK_FALSE,
            descriptor_binding_uniform_texel_buffer_update_after_bind: VkBool32::VK_FALSE,
            descriptor_binding_storage_texel_buffer_update_after_bind: VkBool32::VK_FALSE,
            descriptor_binding_update_unused_while_pending: VkBool32::VK_FALSE,
            descriptor_binding_partially_bound: VkBool32::VK_FALSE,
            descriptor_binding_variable_descriptor_count: VkBool32::VK_FALSE,
            runtime_descriptor_array: VkBool32::VK_FALSE,
        }
    }
}