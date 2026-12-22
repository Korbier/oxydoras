use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use std::ffi::{CStr, c_char, c_void};
use std::marker::PhantomData;
use std::ptr;

/// `'a` est la durée de vie des données pointées : les setters n'en gardent que l'adresse, et le compilateur
/// refuse que la structure leur survive.
#[repr(C)]
#[derive(Debug)]
pub struct VkApplicationInfo<'a> {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub application_name: *const c_char,
    pub application_version: u32,
    pub engine_name: *const c_char,
    pub engine_version: u32,
    pub api_version: u32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkApplicationInfo<'a> {
    pub fn application_name(mut self, name: &'a CStr) -> Self {
        self.application_name = name.as_ptr();
        self
    }

    pub fn application_version(mut self, version: u32) -> Self {
        self.application_version = version;
        self
    }

    pub fn engine_name(mut self, name: &'a CStr) -> Self {
        self.engine_name = name.as_ptr();
        self
    }

    pub fn engine_version(mut self, version: u32) -> Self {
        self.engine_version = version;
        self
    }

    pub fn api_version(mut self, version: u32) -> Self {
        self.api_version = version;
        self
    }
}

impl Default for VkApplicationInfo<'_> {
    fn default() -> Self {
        VkApplicationInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_APPLICATION_INFO,
            p_next: ptr::null(),
            application_name: ptr::null(),
            application_version: 0,
            engine_name: ptr::null(),
            engine_version: 0,
            api_version: u32::default(),
            _marker: PhantomData,
        }
    }
}
