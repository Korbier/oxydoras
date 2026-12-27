use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkPipelineCreateFlags};
use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_state_create_info::VkPipelineColorBlendStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_depth_stencil_state_create_info::VkPipelineDepthStencilStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_dynamic_state_create_info::VkPipelineDynamicStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_input_assembly_state_create_info::VkPipelineInputAssemblyStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_multisample_state_create_info::VkPipelineMultisampleStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_rasterization_state_create_info::VkPipelineRasterizationStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_shader_stage_create_info::VkPipelineShaderStageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_tessellation_state_create_info::VkPipelineTessellationStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::VkPipelineVertexInputStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_viewport_state_create_info::VkPipelineViewportStateCreateInfo;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkGraphicsPipelineCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineCreateFlags,
    stage_count: u32,
    p_stages: *const VkPipelineShaderStageCreateInfo<'a>,
    p_vertex_input_state: *const VkPipelineVertexInputStateCreateInfo<'a>,
    p_input_assembly_state: *const VkPipelineInputAssemblyStateCreateInfo,
    p_tessellation_state: *const VkPipelineTessellationStateCreateInfo,
    p_viewport_state: *const VkPipelineViewportStateCreateInfo<'a>,
    p_rasterization_state: *const VkPipelineRasterizationStateCreateInfo,
    p_multisample_state: *const VkPipelineMultisampleStateCreateInfo<'a>,
    p_depth_stencil_state: *const VkPipelineDepthStencilStateCreateInfo,
    p_color_blend_state: *const VkPipelineColorBlendStateCreateInfo<'a>,
    p_dynamic_state: *const VkPipelineDynamicStateCreateInfo<'a>,
    pub layout: VkNonDispatchableHandle,
    pub render_pass: VkNonDispatchableHandle,
    pub subpass: u32,
    pub base_pipeline_handle: VkNonDispatchableHandle,
    pub base_pipeline_index: i32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkGraphicsPipelineCreateInfo<'a> {
    pub fn flags(mut self, flags: VkPipelineCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn stages(mut self, stages: &'a [VkPipelineShaderStageCreateInfo<'a>]) -> Self {
        self.stage_count = stages.len() as _;
        self.p_stages = stages.as_ptr();
        self
    }

    pub fn vertex_input_state(mut self, vertex_input_state: &'a VkPipelineVertexInputStateCreateInfo<'a>) -> Self {
        self.p_vertex_input_state = vertex_input_state;
        self
    }

    pub fn input_assembly_state(mut self, input_assembly_state: &'a VkPipelineInputAssemblyStateCreateInfo) -> Self {
        self.p_input_assembly_state = input_assembly_state;
        self
    }

    pub fn tessellation_state(mut self, tessellation_state: &'a VkPipelineTessellationStateCreateInfo) -> Self {
        self.p_tessellation_state = tessellation_state;
        self
    }

    pub fn viewport_state(mut self, viewport_state: &'a VkPipelineViewportStateCreateInfo<'a>) -> Self {
        self.p_viewport_state = viewport_state;
        self
    }

    pub fn rasterization_state(mut self, rasterization_state: &'a VkPipelineRasterizationStateCreateInfo) -> Self {
        self.p_rasterization_state = rasterization_state;
        self
    }

    pub fn multisample_state(mut self, multisample_state: &'a VkPipelineMultisampleStateCreateInfo<'a>) -> Self {
        self.p_multisample_state = multisample_state;
        self
    }

    pub fn depth_stencil_state(mut self, depth_stencil_state: &'a VkPipelineDepthStencilStateCreateInfo) -> Self {
        self.p_depth_stencil_state = depth_stencil_state;
        self
    }

    pub fn color_blend_state(mut self, color_blend_state: &'a VkPipelineColorBlendStateCreateInfo<'a>) -> Self {
        self.p_color_blend_state = color_blend_state;
        self
    }

    pub fn dynamic_state(mut self, dynamic_state: &'a VkPipelineDynamicStateCreateInfo<'a>) -> Self {
        self.p_dynamic_state = dynamic_state;
        self
    }

    pub fn layout(mut self, layout: VkNonDispatchableHandle) -> Self {
        self.layout = layout;
        self
    }

    pub fn render_pass(mut self, render_pass: VkNonDispatchableHandle) -> Self {
        self.render_pass = render_pass;
        self
    }

    pub fn subpass(mut self, subpass: u32) -> Self {
        self.subpass = subpass;
        self
    }

    pub fn base_pipeline_handle(mut self, base_pipeline_handle: VkNonDispatchableHandle) -> Self {
        self.base_pipeline_handle = base_pipeline_handle;
        self
    }

    pub fn base_pipeline_index(mut self, base_pipeline_index: i32) -> Self {
        self.base_pipeline_index = base_pipeline_index;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkGraphicsPipelineCreateInfo<'_> {
    fn default() -> Self {
        VkGraphicsPipelineCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineCreateFlags::empty(),
            stage_count: 0,
            p_stages: std::ptr::null(),
            p_vertex_input_state: std::ptr::null(),
            p_input_assembly_state: std::ptr::null(),
            p_tessellation_state: std::ptr::null(),
            p_viewport_state: std::ptr::null(),
            p_rasterization_state: std::ptr::null(),
            p_multisample_state: std::ptr::null(),
            p_depth_stencil_state: std::ptr::null(),
            p_color_blend_state: std::ptr::null(),
            p_dynamic_state: std::ptr::null(),
            layout: VkNonDispatchableHandle::null(),
            render_pass: VkNonDispatchableHandle::null(),
            subpass: 0,
            base_pipeline_handle: VkNonDispatchableHandle::null(),
            base_pipeline_index: -1,
            _marker: PhantomData,
        }
    }
}
