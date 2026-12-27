use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderModuleCreateFlags;
use std::ffi::c_void;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkShaderModuleCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkShaderModuleCreateFlags,
    code_size: usize,
    p_code: *const u32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkShaderModuleCreateInfo<'a> {
    pub fn flags(mut self, flags: VkShaderModuleCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    /// Code SPIR-V, en mots de 32 bits : fixe aussi `code_size`, en octets.
    pub fn code(mut self, code: &'a [u32]) -> Self {
        self.code_size = size_of_val(code);
        self.p_code = code.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkShaderModuleCreateInfo<'_> {
    fn default() -> Self {
        VkShaderModuleCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkShaderModuleCreateFlags::default(),
            code_size: 0,
            p_code: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
