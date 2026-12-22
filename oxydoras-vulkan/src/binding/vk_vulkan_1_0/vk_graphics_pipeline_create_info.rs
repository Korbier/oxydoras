use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkPipelineCreateFlags};
use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_state_create_info::VkPipelineColorBlendStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_depth_stencil_state_create_info::VkPipelineDepthStencilStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_dynamic_state_create_info::VkPipelineDynamicStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_input_assembly_state_create_info::VkPipelineInputAssemblyStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_multisample_create_info::VkPipelineMultisampleCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_rasterization_state_create_info::VkPipelineRasterizationStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_shader_stage_create_info::VkPipelineShaderStageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_tessellation_state_create_info::VkPipelineTessellationStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::VkPipelineVertexInputStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_viewport_state_create_info::VkPipelineViewportStateCreateInfo;

#[repr(C)]
#[derive(Debug)]
pub struct VkGraphicsPipelineCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineCreateFlags,
    pub stage_count: u32,
    pub p_stages: *const VkPipelineShaderStageCreateInfo,
    pub p_vertex_input_state: *const VkPipelineVertexInputStateCreateInfo,
    pub p_input_assembly_state: *const VkPipelineInputAssemblyStateCreateInfo,
    pub p_tessellation_state: *const VkPipelineTessellationStateCreateInfo,
    pub p_viewport_state: *const VkPipelineViewportStateCreateInfo<'a>,
    pub p_rasterization_state: *const VkPipelineRasterizationStateCreateInfo,
    pub p_multisample_state: *const VkPipelineMultisampleCreateInfo,
    pub p_depth_stencil_state: *const VkPipelineDepthStencilStateCreateInfo,
    pub p_color_blend_state: *const VkPipelineColorBlendStateCreateInfo,
    pub p_dynamic_state: *const VkPipelineDynamicStateCreateInfo,
    pub layout: VkNonDispatchableHandle,
    pub render_pass: VkNonDispatchableHandle,
    pub subpass: u32,
    pub base_pipeline_handle: VkNonDispatchableHandle,
    pub base_pipeline_index: i32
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
        }
    }
}
