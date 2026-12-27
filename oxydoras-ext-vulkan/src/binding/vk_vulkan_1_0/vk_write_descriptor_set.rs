use crate::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkInfoStructureType};
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_descriptor_buffer_info::VkDescriptorBufferInfo;
use crate::binding::vk_vulkan_1_0::vk_descriptor_image_info::VkDescriptorImageInfo;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkWriteDescriptorSet<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub dst_set: VkNonDispatchableHandle,
    pub dst_binding: u32,
    pub dst_array_element: u32,
    descriptor_count: u32,
    pub descriptor_type: VkDescriptorType,
    p_image_info: *const VkDescriptorImageInfo,
    p_buffer_info: *const VkDescriptorBufferInfo,
    p_texel_buffer_view: *const VkNonDispatchableHandle,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkWriteDescriptorSet<'a> {
    pub fn dst_set(mut self, dst_set: VkNonDispatchableHandle) -> Self {
        self.dst_set = dst_set;
        self
    }

    pub fn dst_binding(mut self, dst_binding: u32) -> Self {
        self.dst_binding = dst_binding;
        self
    }

    pub fn dst_array_element(mut self, dst_array_element: u32) -> Self {
        self.dst_array_element = dst_array_element;
        self
    }

    pub fn descriptor_type(mut self, descriptor_type: VkDescriptorType) -> Self {
        self.descriptor_type = descriptor_type;
        self
    }

    /// Pour les images et les samplers.
    ///
    /// `image_infos`, `buffer_infos` et `texel_buffer_views` s'excluent : chacun fixe `descriptor_count` et retire
    /// les données des deux autres, donc seul le dernier appel compte.
    pub fn image_infos(mut self, image_infos: &'a [VkDescriptorImageInfo]) -> Self {
        self.descriptor_count = image_infos.len() as _;
        self.p_image_info = image_infos.as_ptr();
        self.p_buffer_info = ptr::null();
        self.p_texel_buffer_view = ptr::null();
        self
    }

    /// Pour les buffers. Remplace les données des deux autres, voir `image_infos`.
    pub fn buffer_infos(mut self, buffer_infos: &'a [VkDescriptorBufferInfo]) -> Self {
        self.descriptor_count = buffer_infos.len() as _;
        self.p_image_info = ptr::null();
        self.p_buffer_info = buffer_infos.as_ptr();
        self.p_texel_buffer_view = ptr::null();
        self
    }

    /// Pour les texel buffers. Remplace les données des deux autres, voir `image_infos`.
    pub fn texel_buffer_views(mut self, texel_buffer_views: &'a [VkNonDispatchableHandle]) -> Self {
        self.descriptor_count = texel_buffer_views.len() as _;
        self.p_image_info = ptr::null();
        self.p_buffer_info = ptr::null();
        self.p_texel_buffer_view = texel_buffer_views.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkWriteDescriptorSet<'_> {
    fn default() -> Self {
        VkWriteDescriptorSet {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET,
            p_next: ptr::null(),
            dst_set: VkNonDispatchableHandle::null(),
            dst_binding: 0,
            dst_array_element: 0,
            descriptor_count: 0,
            descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER,
            p_image_info: ptr::null(),
            p_buffer_info: ptr::null(),
            p_texel_buffer_view: ptr::null(),
            _marker: PhantomData,
        }
    }
}
