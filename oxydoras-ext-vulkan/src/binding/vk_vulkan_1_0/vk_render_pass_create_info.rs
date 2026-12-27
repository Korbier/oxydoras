use crate::binding::vk_vulkan_1_0::vk_attachment_description::VkAttachmentDescription;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkRenderPassCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_subpass_dependency::VkSubpassDependency;
use crate::binding::vk_vulkan_1_0::vk_subpass_description::VkSubpassDescription;
use std::ffi::c_void;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkRenderPassCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkRenderPassCreateFlags,
    attachment_count: u32,
    p_attachments: *const VkAttachmentDescription,
    subpass_count: u32,
    p_subpasses: *const VkSubpassDescription<'a>,
    dependency_count: u32,
    p_dependencies: *const VkSubpassDependency,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkRenderPassCreateInfo<'a> {
    pub fn flags(mut self, flags: VkRenderPassCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn attachments(mut self, attachments: &'a [VkAttachmentDescription]) -> Self {
        self.attachment_count = attachments.len() as _;
        self.p_attachments = attachments.as_ptr();
        self
    }

    pub fn subpasses(mut self, subpasses: &'a [VkSubpassDescription<'a>]) -> Self {
        self.subpass_count = subpasses.len() as _;
        self.p_subpasses = subpasses.as_ptr();
        self
    }

    pub fn dependencies(mut self, dependencies: &'a [VkSubpassDependency]) -> Self {
        self.dependency_count = dependencies.len() as _;
        self.p_dependencies = dependencies.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkRenderPassCreateInfo<'_> {
    fn default() -> Self {
        VkRenderPassCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkRenderPassCreateFlags::default(),
            attachment_count: 0,
            p_attachments: std::ptr::null(),
            subpass_count: 0,
            p_subpasses: std::ptr::null(),
            dependency_count: 0,
            p_dependencies: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
