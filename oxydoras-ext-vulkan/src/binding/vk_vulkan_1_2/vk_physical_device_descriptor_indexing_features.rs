use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::marker::PhantomData;
use crate::binding::vk_chain::{impl_extends, impl_tagged_structure};
use crate::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use crate::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;

#[repr(C)]
#[derive(Debug)]
pub struct VkPhysicalDeviceDescriptorIndexingFeatures<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *mut c_void,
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
    _marker: PhantomData<&'a ()>,
}

impl VkPhysicalDeviceDescriptorIndexingFeatures<'_> {
    pub fn shader_input_attachment_array_dynamic_indexing(mut self, shader_input_attachment_array_dynamic_indexing: VkBool32) -> Self {
        self.shader_input_attachment_array_dynamic_indexing = shader_input_attachment_array_dynamic_indexing;
        self
    }

    pub fn shader_uniform_texel_buffer_array_dynamic_indexing(mut self, shader_uniform_texel_buffer_array_dynamic_indexing: VkBool32) -> Self {
        self.shader_uniform_texel_buffer_array_dynamic_indexing = shader_uniform_texel_buffer_array_dynamic_indexing;
        self
    }

    pub fn shader_storage_texel_buffer_array_dynamic_indexing(mut self, shader_storage_texel_buffer_array_dynamic_indexing: VkBool32) -> Self {
        self.shader_storage_texel_buffer_array_dynamic_indexing = shader_storage_texel_buffer_array_dynamic_indexing;
        self
    }

    pub fn shader_uniform_buffer_array_non_uniform_indexing(mut self, shader_uniform_buffer_array_non_uniform_indexing: VkBool32) -> Self {
        self.shader_uniform_buffer_array_non_uniform_indexing = shader_uniform_buffer_array_non_uniform_indexing;
        self
    }

    pub fn shader_sampled_image_array_non_uniform_indexing(mut self, shader_sampled_image_array_non_uniform_indexing: VkBool32) -> Self {
        self.shader_sampled_image_array_non_uniform_indexing = shader_sampled_image_array_non_uniform_indexing;
        self
    }

    pub fn shader_storage_buffer_array_non_uniform_indexing(mut self, shader_storage_buffer_array_non_uniform_indexing: VkBool32) -> Self {
        self.shader_storage_buffer_array_non_uniform_indexing = shader_storage_buffer_array_non_uniform_indexing;
        self
    }

    pub fn shader_storage_image_array_non_uniform_indexing(mut self, shader_storage_image_array_non_uniform_indexing: VkBool32) -> Self {
        self.shader_storage_image_array_non_uniform_indexing = shader_storage_image_array_non_uniform_indexing;
        self
    }

    pub fn shader_input_attachment_array_non_uniform_indexing(mut self, shader_input_attachment_array_non_uniform_indexing: VkBool32) -> Self {
        self.shader_input_attachment_array_non_uniform_indexing = shader_input_attachment_array_non_uniform_indexing;
        self
    }

    pub fn shader_uniform_texel_buffer_array_non_uniform_indexing(mut self, shader_uniform_texel_buffer_array_non_uniform_indexing: VkBool32) -> Self {
        self.shader_uniform_texel_buffer_array_non_uniform_indexing = shader_uniform_texel_buffer_array_non_uniform_indexing;
        self
    }

    pub fn shader_storage_texel_buffer_array_non_uniform_indexing(mut self, shader_storage_texel_buffer_array_non_uniform_indexing: VkBool32) -> Self {
        self.shader_storage_texel_buffer_array_non_uniform_indexing = shader_storage_texel_buffer_array_non_uniform_indexing;
        self
    }

    pub fn descriptor_binding_uniform_buffer_update_after_bind(mut self, descriptor_binding_uniform_buffer_update_after_bind: VkBool32) -> Self {
        self.descriptor_binding_uniform_buffer_update_after_bind = descriptor_binding_uniform_buffer_update_after_bind;
        self
    }

    pub fn descriptor_binding_sampled_image_update_after_bind(mut self, descriptor_binding_sampled_image_update_after_bind: VkBool32) -> Self {
        self.descriptor_binding_sampled_image_update_after_bind = descriptor_binding_sampled_image_update_after_bind;
        self
    }

    pub fn descriptor_binding_storage_image_update_after_bind(mut self, descriptor_binding_storage_image_update_after_bind: VkBool32) -> Self {
        self.descriptor_binding_storage_image_update_after_bind = descriptor_binding_storage_image_update_after_bind;
        self
    }

    pub fn descriptor_binding_storage_buffer_update_after_bind(mut self, descriptor_binding_storage_buffer_update_after_bind: VkBool32) -> Self {
        self.descriptor_binding_storage_buffer_update_after_bind = descriptor_binding_storage_buffer_update_after_bind;
        self
    }

    pub fn descriptor_binding_uniform_texel_buffer_update_after_bind(mut self, descriptor_binding_uniform_texel_buffer_update_after_bind: VkBool32) -> Self {
        self.descriptor_binding_uniform_texel_buffer_update_after_bind = descriptor_binding_uniform_texel_buffer_update_after_bind;
        self
    }

    pub fn descriptor_binding_storage_texel_buffer_update_after_bind(mut self, descriptor_binding_storage_texel_buffer_update_after_bind: VkBool32) -> Self {
        self.descriptor_binding_storage_texel_buffer_update_after_bind = descriptor_binding_storage_texel_buffer_update_after_bind;
        self
    }

    pub fn descriptor_binding_update_unused_while_pending(mut self, descriptor_binding_update_unused_while_pending: VkBool32) -> Self {
        self.descriptor_binding_update_unused_while_pending = descriptor_binding_update_unused_while_pending;
        self
    }

    pub fn descriptor_binding_partially_bound(mut self, descriptor_binding_partially_bound: VkBool32) -> Self {
        self.descriptor_binding_partially_bound = descriptor_binding_partially_bound;
        self
    }

    pub fn descriptor_binding_variable_descriptor_count(mut self, descriptor_binding_variable_descriptor_count: VkBool32) -> Self {
        self.descriptor_binding_variable_descriptor_count = descriptor_binding_variable_descriptor_count;
        self
    }

    pub fn runtime_descriptor_array(mut self, runtime_descriptor_array: VkBool32) -> Self {
        self.runtime_descriptor_array = runtime_descriptor_array;
        self
    }
}

impl Default for VkPhysicalDeviceDescriptorIndexingFeatures<'_> {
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
            _marker: PhantomData,
        }
    }
}

impl_tagged_structure!(VkPhysicalDeviceDescriptorIndexingFeatures);
impl_extends!(VkPhysicalDeviceDescriptorIndexingFeatures => VkDeviceCreateInfo, VkPhysicalDeviceFeatures2);
