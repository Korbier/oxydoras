use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{
    VkPipelineShaderStageCreateFlags, VkShaderStageFlags,
};
use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};
use std::ffi::CStr;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineShaderStageCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineShaderStageCreateFlags,
    pub stage: VkShaderStageFlags,
    pub module: VkNonDispatchableHandle,
    p_name: *const i8,
    p_specialization_info: *const VkSpecializationInfo<'a>,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPipelineShaderStageCreateInfo<'a> {
    pub fn flags(mut self, flags: VkPipelineShaderStageCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn stage(mut self, stage: VkShaderStageFlags) -> Self {
        self.stage = stage;
        self
    }

    pub fn module(mut self, module: VkNonDispatchableHandle) -> Self {
        self.module = module;
        self
    }

    /// Nom du point d'entrée du shader, en général `c"main"`.
    pub fn name(mut self, name: &'a CStr) -> Self {
        self.p_name = name.as_ptr().cast();
        self
    }

    pub fn specialization_info(mut self, specialization_info: &'a VkSpecializationInfo<'a>) -> Self {
        self.p_specialization_info = specialization_info;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPipelineShaderStageCreateInfo<'_> {
    fn default() -> Self {
        VkPipelineShaderStageCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineShaderStageCreateFlags::default(),
            stage: VkShaderStageFlags::default(),
            module: VkNonDispatchableHandle::default(),
            p_name: std::ptr::null(),
            p_specialization_info: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct VkSpecializationInfo<'a> {
    map_entry_count: u32,
    p_map_entries: *const VkSpecializationMapEntry,
    data_size: usize,
    p_data: *const c_void,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkSpecializationInfo<'a> {
    /// `map_entries` indique où lire chaque constante de spécialisation dans `data`.
    pub fn new(map_entries: &'a [VkSpecializationMapEntry], data: &'a [u8]) -> Self {
        Self {
            map_entry_count: map_entries.len() as _,
            p_map_entries: map_entries.as_ptr(),
            data_size: data.len(),
            p_data: data.as_ptr().cast(),
            _marker: PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct VkSpecializationMapEntry {
    pub constant_id: u32,
    pub offset: u32,
    pub size: usize,
}
