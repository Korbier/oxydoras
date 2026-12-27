use bitflags::bitflags;

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkSampleCountFlags: u32 {
        const VK_SAMPLE_COUNT_1_BIT = 0x00000001;
        const VK_SAMPLE_COUNT_2_BIT = 0x00000002;
        const VK_SAMPLE_COUNT_4_BIT = 0x00000004;
        const VK_SAMPLE_COUNT_8_BIT = 0x00000008;
        const VK_SAMPLE_COUNT_16_BIT = 0x00000010;
        const VK_SAMPLE_COUNT_32_BIT = 0x00000020;
        const VK_SAMPLE_COUNT_64_BIT = 0x00000040;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkImageCreateFlags: u32 {
        const VK_IMAGE_CREATE_SPARSE_BINDING_BIT = 0x00000001;
        const VK_IMAGE_CREATE_SPARSE_RESIDENCY_BIT = 0x00000002;
        const VK_IMAGE_CREATE_SPARSE_ALIASED_BIT = 0x00000004;
        const VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT = 0x00000008;
        const VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT = 0x00000010;
        const VK_IMAGE_CREATE_ALIAS_BIT = 0x00000400;
        const VK_IMAGE_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT = 0x00000040;
        const VK_IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT = 0x00000020;
        const VK_IMAGE_CREATE_BLOCK_TEXEL_VIEW_COMPATIBLE_BIT = 0x00000080;
        const VK_IMAGE_CREATE_EXTENDED_USAGE_BIT = 0x00000100;
        const VK_IMAGE_CREATE_PROTECTED_BIT = 0x00000800;
        const VK_IMAGE_CREATE_DISJOINT_BIT = 0x00000200;
        const VK_IMAGE_CREATE_CORNER_SAMPLED_BIT_NV = 0x00002000;
        const VK_IMAGE_CREATE_SAMPLE_LOCATIONS_COMPATIBLE_DEPTH_BIT_EXT = 0x00001000;
        const VK_IMAGE_CREATE_SUBSAMPLED_BIT_EXT = 0x00004000;
        const VK_IMAGE_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT = 0x00010000;
        const VK_IMAGE_CREATE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_BIT_EXT = 0x00040000;
        const VK_IMAGE_CREATE_2D_VIEW_COMPATIBLE_BIT_EXT = 0x00020000;
        const VK_IMAGE_CREATE_VIDEO_PROFILE_INDEPENDENT_BIT_KHR = 0x00100000;
        const VK_IMAGE_CREATE_FRAGMENT_DENSITY_MAP_OFFSET_BIT_EXT = 0x00008000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkImageViewCreateFlags: u32 {
        const VK_IMAGE_VIEW_CREATE_FRAGMENT_DENSITY_MAP_DYNAMIC_BIT_EXT = 0x00000001;
        const VK_IMAGE_VIEW_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT = 0x00000004;
        const VK_IMAGE_VIEW_CREATE_FRAGMENT_DENSITY_MAP_DEFERRED_BIT_EXT = 0x00000002;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkDeviceQueueCreateFlags: u32 {
        const VK_DEVICE_QUEUE_CREATE_PROTECTED_BIT = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkDeviceCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkQueryPoolCreateFlags: u32 {
        const VK_QUERY_POOL_CREATE_RESET_BIT_KHR = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkInstanceCreateFlags: u32 {
        const VK_INSTANCE_CREATE_ENUMERATE_PORTABILITY_BIT_KHR = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkQueueFlags: u32 {
        const VK_QUEUE_GRAPHICS_BIT = 0x00000001;
        const VK_QUEUE_COMPUTE_BIT = 0x00000002;
        const VK_QUEUE_TRANSFER_BIT = 0x00000004;
        const VK_QUEUE_SPARSE_BINDING_BIT = 0x00000008;
        const VK_QUEUE_PROTECTED_BIT = 0x00000010;
        const VK_QUEUE_VIDEO_DECODE_BIT_KHR = 0x00000020;
        const VK_QUEUE_VIDEO_ENCODE_BIT_KHR = 0x00000040;
        const VK_QUEUE_OPTICAL_FLOW_BIT_NV = 0x00000100;
        const VK_QUEUE_DATA_GRAPH_BIT_ARM = 0x00000400;
    }
}

impl VkQueueFlags {
    pub fn is_graphics(&self) -> bool {
        self.contains(Self::VK_QUEUE_GRAPHICS_BIT)
    }
    pub fn is_compute(&self) -> bool {
        self.contains(Self::VK_QUEUE_COMPUTE_BIT)
    }
    pub fn is_transfer(&self) -> bool {
        self.contains(Self::VK_QUEUE_TRANSFER_BIT)
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkImageUsageFlags: u32 {
        const VK_IMAGE_USAGE_TRANSFER_SRC_BIT = 0x00000001;
        const VK_IMAGE_USAGE_TRANSFER_DST_BIT = 0x00000002;
        const VK_IMAGE_USAGE_SAMPLED_BIT = 0x00000004;
        const VK_IMAGE_USAGE_STORAGE_BIT = 0x00000008;
        const VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT = 0x00000010;
        const VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT = 0x00000020;
        const VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT = 0x00000040;
        const VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT = 0x00000080;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkImageAspectFlags: u32 {
        const VK_IMAGE_ASPECT_COLOR_BIT = 0x00000001;
        const VK_IMAGE_ASPECT_DEPTH_BIT = 0x00000002;
        const VK_IMAGE_ASPECT_STENCIL_BIT = 0x00000004;
        const VK_IMAGE_ASPECT_METADATA_BIT = 0x00000008;
        const VK_IMAGE_ASPECT_PLANE_0_BIT = 0x00000010;
        const VK_IMAGE_ASPECT_PLANE_1_BIT = 0x00000020;
        const VK_IMAGE_ASPECT_PLANE_2_BIT = 0x00000040;
        const VK_IMAGE_ASPECT_NONE = 0;
        const VK_IMAGE_ASPECT_MEMORY_PLANE_0_BIT_EXT = 0x00000080;
        const VK_IMAGE_ASPECT_MEMORY_PLANE_1_BIT_EXT = 0x00000100;
        const VK_IMAGE_ASPECT_MEMORY_PLANE_2_BIT_EXT = 0x00000200;
        const VK_IMAGE_ASPECT_MEMORY_PLANE_3_BIT_EXT = 0x00000400;
        const VK_IMAGE_ASPECT_PLANE_0_BIT_KHR = 0x00000010;
        const VK_IMAGE_ASPECT_PLANE_1_BIT_KHR = 0x00000020;
        const VK_IMAGE_ASPECT_PLANE_2_BIT_KHR = 0x00000040;
        const VK_IMAGE_ASPECT_NONE_KHR = 0;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkShaderStageFlags: u32 {
        const VK_SHADER_STAGE_VERTEX_BIT = 0x00000001;
        const VK_SHADER_STAGE_TESSELLATION_CONTROL_BIT = 0x00000002;
        const VK_SHADER_STAGE_TESSELLATION_EVALUATION_BIT = 0x00000004;
        const VK_SHADER_STAGE_GEOMETRY_BIT = 0x00000008;
        const VK_SHADER_STAGE_FRAGMENT_BIT = 0x00000010;
        const VK_SHADER_STAGE_COMPUTE_BIT = 0x00000020;
        const VK_SHADER_STAGE_ALL_GRAPHICS = 0x0000001F;
        const VK_SHADER_STAGE_ALL = 0x7FFFFFFF;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkShaderModuleCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineShaderStageCreateFlags: u32 {
        const VK_PIPELINE_SHADER_STAGE_CREATE_ALLOW_VARYING_SUBGROUP_SIZE_BIT = 0x00000001;
        const VK_PIPELINE_SHADER_STAGE_CREATE_REQUIRE_FULL_SUBGROUPS_BIT = 0x00000002;
        const VK_PIPELINE_SHADER_STAGE_CREATE_ALLOW_VARYING_SUBGROUP_SIZE_BIT_EXT = 0x00000001;
        const VK_PIPELINE_SHADER_STAGE_CREATE_REQUIRE_FULL_SUBGROUPS_BIT_EXT = 0x00000002;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineVertexInputStateCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineInputAssemblyStateCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineViewportStateCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineRasterizationStateCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkCullModeFlags: u32 {
        const VK_CULL_MODE_NONE = 0x00000000;
        const VK_CULL_MODE_FRONT_BIT = 0x00000001;
        const VK_CULL_MODE_BACK_BIT = 0x00000002;
        const VK_CULL_MODE_FRONT_AND_BACK = 0x00000003;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineMultisampleStateCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkColorComponentFlags: u32 {
        const VK_COLOR_COMPONENT_R_BIT = 0x00000001;
        const VK_COLOR_COMPONENT_G_BIT = 0x00000002;
        const VK_COLOR_COMPONENT_B_BIT = 0x00000004;
        const VK_COLOR_COMPONENT_A_BIT = 0x00000008;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineColorBlendStateCreateFlags: u32 {
        const VK_PIPELINE_COLOR_BLEND_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_BIT_EXT = 0x00000001;
        const VK_PIPELINE_COLOR_BLEND_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_BIT_ARM = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineDynamicStateCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineLayoutCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkAttachmentDescriptionFlags: u32 {
        const VK_ATTACHMENT_DESCRIPTION_MAY_ALIAS_BIT = 0x00000001;
        const VK_ATTACHMENT_DESCRIPTION_RESOLVE_SKIP_TRANSFER_FUNCTION_BIT_KHR = 0x00000002;
        const VK_ATTACHMENT_DESCRIPTION_RESOLVE_ENABLE_TRANSFER_FUNCTION_BIT_KHR = 0x00000004;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkSubpassDescriptionFlagBits: u32 {
        const VK_SUBPASS_DESCRIPTION_PER_VIEW_ATTRIBUTES_BIT_NVX = 0x00000001;
        const VK_SUBPASS_DESCRIPTION_PER_VIEW_POSITION_X_ONLY_BIT_NVX = 0x00000002;
        const VK_SUBPASS_DESCRIPTION_TILE_SHADING_APRON_BIT_QCOM = 0x00000100;
        const VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_COLOR_ACCESS_BIT_EXT = 0x00000010;
        const VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_DEPTH_ACCESS_BIT_EXT = 0x00000020;
        const VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_STENCIL_ACCESS_BIT_EXT = 0x00000040;
        const VK_SUBPASS_DESCRIPTION_ENABLE_LEGACY_DITHERING_BIT_EXT = 0x00000080;
        const VK_SUBPASS_DESCRIPTION_FRAGMENT_REGION_BIT_EXT = 0x00000004;
        const VK_SUBPASS_DESCRIPTION_CUSTOM_RESOLVE_BIT_EXT = 0x00000008;
        const VK_SUBPASS_DESCRIPTION_FRAGMENT_REGION_BIT_QCOM = 0x00000004;
        const VK_SUBPASS_DESCRIPTION_SHADER_RESOLVE_BIT_QCOM = 0x00000008;
        const VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_COLOR_ACCESS_BIT_ARM = 0x00000010;
        const VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_DEPTH_ACCESS_BIT_ARM = 0x00000020;
        const VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_STENCIL_ACCESS_BIT_ARM = 0x00000040;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkRenderPassCreateFlags : u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineStageFlags : u32 {
        const VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT = 0x00000001;
        const VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT = 0x00000002;
        const VK_PIPELINE_STAGE_VERTEX_INPUT_BIT = 0x00000004;
        const VK_PIPELINE_STAGE_VERTEX_SHADER_BIT = 0x00000008;
        const VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT = 0x00000010;
        const VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT = 0x00000020;
        const VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT = 0x00000040;
        const VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT = 0x00000080;
        const VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT = 0x00000100;
        const VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT = 0x00000200;
        const VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT = 0x00000400;
        const VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT = 0x00000800;
        const VK_PIPELINE_STAGE_TRANSFER_BIT = 0x00001000;
        const VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT = 0x00002000;
        const VK_PIPELINE_STAGE_HOST_BIT = 0x00004000;
        const VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT = 0x00008000;
        const VK_PIPELINE_STAGE_ALL_COMMANDS_BIT = 0x00010000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkDescriptorPoolResetFlags : u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkAccessFlags : u32 {
        const VK_ACCESS_INDIRECT_COMMAND_READ_BIT = 0x00000001;
        const VK_ACCESS_INDEX_READ_BIT = 0x00000002;
        const VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT = 0x00000004;
        const VK_ACCESS_UNIFORM_READ_BIT = 0x00000008;
        const VK_ACCESS_INPUT_ATTACHMENT_READ_BIT = 0x00000010;
        const VK_ACCESS_SHADER_READ_BIT = 0x00000020;
        const VK_ACCESS_SHADER_WRITE_BIT = 0x00000040;
        const VK_ACCESS_COLOR_ATTACHMENT_READ_BIT = 0x00000080;
        const VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT = 0x00000100;
        const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT = 0x00000200;
        const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT = 0x00000400;
        const VK_ACCESS_TRANSFER_READ_BIT = 0x00000800;
        const VK_ACCESS_TRANSFER_WRITE_BIT = 0x00001000;
        const VK_ACCESS_HOST_READ_BIT = 0x00002000;
        const VK_ACCESS_HOST_WRITE_BIT = 0x00004000;
        const VK_ACCESS_MEMORY_READ_BIT = 0x00008000;
        const VK_ACCESS_MEMORY_WRITE_BIT = 0x00010000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkDependencyFlagBits : u32 {
        const VK_DEPENDENCY_BY_REGION_BIT = 0x00000001;
        const VK_DEPENDENCY_VIEW_LOCAL_BIT = 0x00000002;
        const VK_DEPENDENCY_DEVICE_GROUP_BIT = 0x00000004;
        const VK_DEPENDENCY_FEEDBACK_LOOP_BIT_EXT = 0x00000008;
        const VK_DEPENDENCY_QUEUE_FAMILY_OWNERSHIP_TRANSFER_USE_ALL_STAGES_BIT_KHR = 0x00000020;
        const VK_DEPENDENCY_ASYMMETRIC_EVENT_BIT_KHR = 0x00000040;
        const VK_DEPENDENCY_VIEW_LOCAL_BIT_KHR = 0x00000002;
        const VK_DEPENDENCY_DEVICE_GROUP_BIT_KHR = 0x00000004;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineCreateFlags: u32 {
        const VK_PIPELINE_CREATE_DISABLE_OPTIMIZATION_BIT = 0x00000001;
        const VK_PIPELINE_CREATE_ALLOW_DERIVATIVES_BIT = 0x00000002;
        const VK_PIPELINE_CREATE_DERIVATIVE_BIT = 0x00000004;
        const VK_PIPELINE_CREATE_DISPATCH_BASE_BIT = 0x00000010;
        const VK_PIPELINE_CREATE_VIEW_INDEX_FROM_DEVICE_INDEX_BIT = 0x00000008;
        const VK_PIPELINE_CREATE_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT = 0x00000100;
        const VK_PIPELINE_CREATE_EARLY_RETURN_ON_FAILURE_BIT = 0x00000200;
        const VK_PIPELINE_CREATE_NO_PROTECTED_ACCESS_BIT = 0x08000000;
        const VK_PIPELINE_CREATE_PROTECTED_ACCESS_ONLY_BIT = 0x40000000;
        const VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_ANY_HIT_SHADERS_BIT_KHR = 0x00004000;
        const VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_CLOSEST_HIT_SHADERS_BIT_KHR = 0x00008000;
        const VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_MISS_SHADERS_BIT_KHR = 0x00010000;
        const VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_INTERSECTION_SHADERS_BIT_KHR = 0x00020000;
        const VK_PIPELINE_CREATE_RAY_TRACING_SKIP_TRIANGLES_BIT_KHR = 0x00001000;
        const VK_PIPELINE_CREATE_RAY_TRACING_SKIP_AABBS_BIT_KHR = 0x00002000;
        const VK_PIPELINE_CREATE_RAY_TRACING_SHADER_GROUP_HANDLE_CAPTURE_REPLAY_BIT_KHR = 0x00080000;
        const VK_PIPELINE_CREATE_DEFER_COMPILE_BIT_NV = 0x00000020;
        const VK_PIPELINE_CREATE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT = 0x00400000;
        const VK_PIPELINE_CREATE_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR = 0x00200000;
        const VK_PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR = 0x00000040;
        const VK_PIPELINE_CREATE_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR = 0x00000080;
        const VK_PIPELINE_CREATE_INDIRECT_BINDABLE_BIT_NV = 0x00040000;
        const VK_PIPELINE_CREATE_LIBRARY_BIT_KHR = 0x00000800;
        const VK_PIPELINE_CREATE_DESCRIPTOR_BUFFER_BIT_EXT = 0x20000000;
        const VK_PIPELINE_CREATE_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT = 0x00800000;
        const VK_PIPELINE_CREATE_LINK_TIME_OPTIMIZATION_BIT_EXT = 0x00000400;
        const VK_PIPELINE_CREATE_RAY_TRACING_ALLOW_MOTION_BIT_NV = 0x00100000;
        const VK_PIPELINE_CREATE_COLOR_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT = 0x02000000;
        const VK_PIPELINE_CREATE_DEPTH_STENCIL_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT = 0x04000000;
        const VK_PIPELINE_CREATE_RAY_TRACING_OPACITY_MICROMAP_BIT_EXT = 0x01000000;
        const VK_PIPELINE_CREATE_DISPATCH_BASE = 0x00000010;
        const VK_PIPELINE_CREATE_VIEW_INDEX_FROM_DEVICE_INDEX_BIT_KHR = 0x00000008;
        const VK_PIPELINE_CREATE_DISPATCH_BASE_BIT_KHR = 0x00000010;
        const VK_PIPELINE_CREATE_DISPATCH_BASE_KHR = 0x00000010;
        const VK_PIPELINE_RASTERIZATION_STATE_CREATE_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT = 0x00400000;
        const VK_PIPELINE_RASTERIZATION_STATE_CREATE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR = 0x00200000;
        const VK_PIPELINE_CREATE_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT_EXT = 0x00000100;
        const VK_PIPELINE_CREATE_EARLY_RETURN_ON_FAILURE_BIT_EXT = 0x00000200;
        const VK_PIPELINE_CREATE_NO_PROTECTED_ACCESS_BIT_EXT = 0x08000000;
        const VK_PIPELINE_CREATE_PROTECTED_ACCESS_ONLY_BIT_EXT = 0x40000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineTessellationStateCreateFlags : u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkPipelineDepthStencilStateCreateFlags : u32 {
        const VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_DEPTH_ACCESS_BIT_EXT = 0x00000001;
        const VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_STENCIL_ACCESS_BIT_EXT = 0x00000002;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkFramebufferCreateFlags: u32 {
        const VK_FRAMEBUFFER_CREATE_IMAGELESS_BIT = 0x00000001;
        const VK_FRAMEBUFFER_CREATE_IMAGELESS_BIT_KHR = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkCommandPoolCreateFlags: u32 {
        const VK_COMMAND_POOL_CREATE_TRANSIENT_BIT = 0x00000001;
        const VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT = 0x00000002;
        const VK_COMMAND_POOL_CREATE_PROTECTED_BIT = 0x00000004;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkCommandBufferUsageFlags : u32 {
        const VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT = 0x00000001;
        const VK_COMMAND_BUFFER_USAGE_RENDER_PASS_CONTINUE_BIT = 0x00000002;
        const VK_COMMAND_BUFFER_USAGE_SIMULTANEOUS_USE_BIT = 0x00000004;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkQueryControlFlags : u32 {
        const VK_QUERY_CONTROL_PRECISE_BIT = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkQueryPipelineStatisticFlags : u32 {
        const VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_VERTICES_BIT = 0x00000001;
        const VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_PRIMITIVES_BIT = 0x00000002;
        const VK_QUERY_PIPELINE_STATISTIC_VERTEX_SHADER_INVOCATIONS_BIT = 0x00000004;
        const VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_INVOCATIONS_BIT = 0x00000008;
        const VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_PRIMITIVES_BIT = 0x00000010;
        const VK_QUERY_PIPELINE_STATISTIC_CLIPPING_INVOCATIONS_BIT = 0x00000020;
        const VK_QUERY_PIPELINE_STATISTIC_CLIPPING_PRIMITIVES_BIT = 0x00000040;
        const VK_QUERY_PIPELINE_STATISTIC_FRAGMENT_SHADER_INVOCATIONS_BIT = 0x00000080;
        const VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_CONTROL_SHADER_PATCHES_BIT = 0x00000100;
        const VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_EVALUATION_SHADER_INVOCATIONS_BIT = 0x00000200;
        const VK_QUERY_PIPELINE_STATISTIC_COMPUTE_SHADER_INVOCATIONS_BIT = 0x00000400;
        const VK_QUERY_PIPELINE_STATISTIC_TASK_SHADER_INVOCATIONS_BIT_EXT = 0x00000800;
        const VK_QUERY_PIPELINE_STATISTIC_MESH_SHADER_INVOCATIONS_BIT_EXT = 0x00001000;
        const VK_QUERY_PIPELINE_STATISTIC_CLUSTER_CULLING_SHADER_INVOCATIONS_BIT_HUAWEI = 0x00002000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkSemaphoreCreateFlags: u32 {
        const RESERVED = 0x00000000;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkCommandBufferResetFlags: u32 {
        const VK_COMMAND_BUFFER_RESET_RELEASE_RESOURCES_BIT = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkFenceCreateFlags: u32 {
        const VK_FENCE_CREATE_SIGNALED_BIT = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkBufferCreateFlags: u32 {
        const VK_BUFFER_CREATE_SPARSE_BINDING_BIT = 0x00000001;
        const VK_BUFFER_CREATE_SPARSE_RESIDENCY_BIT = 0x00000002;
        const VK_BUFFER_CREATE_SPARSE_ALIASED_BIT = 0x00000004;
        const VK_BUFFER_CREATE_PROTECTED_BIT = 0x00000008;
        const VK_BUFFER_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT = 0x00000010;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkBufferUsageFlags: u32 {
        const VK_BUFFER_USAGE_TRANSFER_SRC_BIT = 0x00000001;
        const VK_BUFFER_USAGE_TRANSFER_DST_BIT = 0x00000002;
        const VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT = 0x00000004;
        const VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT = 0x00000008;
        const VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT = 0x00000010;
        const VK_BUFFER_USAGE_STORAGE_BUFFER_BIT = 0x00000020;
        const VK_BUFFER_USAGE_INDEX_BUFFER_BIT = 0x00000040;
        const VK_BUFFER_USAGE_VERTEX_BUFFER_BIT = 0x00000080;
        const VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT = 0x00000100;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkMemoryPropertyFlags: u32 {
        const VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT = 0x00000001;
        const VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT = 0x00000002;
        const VK_MEMORY_PROPERTY_HOST_COHERENT_BIT = 0x00000004;
        const VK_MEMORY_PROPERTY_HOST_CACHED_BIT = 0x00000008;
        const VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT = 0x00000010;
        const VK_MEMORY_PROPERTY_PROTECTED_BIT = 0x00000020;
        const VK_MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD = 0x00000040;
        const VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD = 0x00000080;
        const VK_MEMORY_PROPERTY_RDMA_CAPABLE_BIT_NV = 0x00000100;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkMemoryHeapFlags: u32 {
        const VK_MEMORY_HEAP_DEVICE_LOCAL_BIT = 0x00000001;
        const VK_MEMORY_HEAP_MULTI_INSTANCE_BIT = 0x00000002;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkMemoryMapFlags: u32 {
        const VK_MEMORY_MAP_PLACED_BIT_EXT = 0x00000001;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkDescriptorSetLayoutCreateFlags: u32 {
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT = 0x00000002;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_PUSH_DESCRIPTOR_BIT = 0x00000001;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_DESCRIPTOR_BUFFER_BIT_EXT = 0x00000010;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_EMBEDDED_IMMUTABLE_SAMPLERS_BIT_EXT = 0x00000020;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_INDIRECT_BINDABLE_BIT_NV = 0x00000080;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_HOST_ONLY_POOL_BIT_EXT = 0x00000004;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_PER_STAGE_BIT_NV = 0x00000040;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_PUSH_DESCRIPTOR_BIT_KHR = 0x00000001;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT_EXT = 0x00000002;
        const VK_DESCRIPTOR_SET_LAYOUT_CREATE_HOST_ONLY_POOL_BIT_VALVE = 0x00000004;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkDescriptorPoolCreateFlags : u32 {
        const VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT = 0x00000001;
        const VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT = 0x00000002;
        const VK_DESCRIPTOR_POOL_CREATE_HOST_ONLY_BIT_EXT = 0x00000004;
        const VK_DESCRIPTOR_POOL_CREATE_ALLOW_OVERALLOCATION_SETS_BIT_NV = 0x00000008;
        const VK_DESCRIPTOR_POOL_CREATE_ALLOW_OVERALLOCATION_POOLS_BIT_NV = 0x00000010;
        const VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT_EXT = 0x00000002;
        const VK_DESCRIPTOR_POOL_CREATE_HOST_ONLY_BIT_VALVE = 0x00000004;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkDependencyFlags : u32 {
        const VK_DEPENDENCY_BY_REGION_BIT = 0x00000001;
        const VK_DEPENDENCY_DEVICE_GROUP_BIT = 0x00000004;
        const VK_DEPENDENCY_VIEW_LOCAL_BIT = 0x00000002;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkSamplerCreateFlags: u32 {
        const VK_SAMPLER_CREATE_SUBSAMPLED_BIT_EXT = 0x00000001;
        const VK_SAMPLER_CREATE_SUBSAMPLED_COARSE_RECONSTRUCTION_BIT_EXT = 0x00000002;
        const VK_SAMPLER_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT = 0x00000008;
        const VK_SAMPLER_CREATE_NON_SEAMLESS_CUBE_MAP_BIT_EXT = 0x00000004;
        const VK_SAMPLER_CREATE_IMAGE_PROCESSING_BIT_QCOM = 0x00000010;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkQueryResultFlags : u32 {
        const VK_QUERY_RESULT_64_BIT = 0x00000001;
        const VK_QUERY_RESULT_WAIT_BIT = 0x00000002;
        const VK_QUERY_RESULT_WITH_AVAILABILITY_BIT = 0x00000004;
        const VK_QUERY_RESULT_PARTIAL_BIT = 0x00000008;
    }
}
