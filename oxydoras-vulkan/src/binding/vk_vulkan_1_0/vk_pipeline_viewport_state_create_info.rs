use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineViewportStateCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_types::{VkRect2D, VkViewport};
use std::ffi::c_void;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineViewportStateCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineViewportStateCreateFlags,
    viewport_count: u32,
    p_viewports: *const VkViewport,
    scissor_count: u32,
    p_scissors: *const VkRect2D,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPipelineViewportStateCreateInfo<'a> {
    /// Un viewport et un scissor fixes. La structure ne garde que leur adresse : `'a` oblige l'appelant à
    /// les conserver aussi longtemps qu'elle.
    pub fn new(viewport: &'a VkViewport, scissor: &'a VkRect2D) -> Self {
        Self {
            viewport_count: 1,
            p_viewports: viewport,
            scissor_count: 1,
            p_scissors: scissor,
            ..Self::default()
        }
    }

    /// Un viewport et un scissor dynamiques, à fournir par `vk_cmd_set_viewport` et `vk_cmd_set_scissor`.
    ///
    /// Le pipeline doit déclarer les états dynamiques `VK_DYNAMIC_STATE_VIEWPORT` et
    /// `VK_DYNAMIC_STATE_SCISSOR`. Seul leur nombre est indiqué ici.
    pub fn dynamic() -> Self {
        Self {
            viewport_count: 1,
            scissor_count: 1,
            ..Self::default()
        }
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPipelineViewportStateCreateInfo<'_> {
    fn default() -> Self {
        VkPipelineViewportStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineViewportStateCreateFlags::default(),
            viewport_count: 0,
            p_viewports: std::ptr::null(),
            scissor_count: 0,
            p_scissors: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
