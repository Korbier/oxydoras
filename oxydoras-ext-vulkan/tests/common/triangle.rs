//! Le dessin d'un triangle indexé avec dynamic rendering. Le test `006_triangle.rs` en vérifie les pixels.
//! L'exemple `2000_triangle_binding` d'`oxydoras-example`, qui a sa propre copie, l'affiche dans une fenêtre.

use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDynamicState, VkFormat, VkIndexType, VkPipelineBindPoint, VkVertexInputRate};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkCullModeFlags, VkShaderStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_graphics_pipeline_create_info::VkGraphicsPipelineCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_state_create_info::VkPipelineColorBlendStateCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_dynamic_state_create_info::VkPipelineDynamicStateCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_input_assembly_state_create_info::VkPipelineInputAssemblyStateCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_layout_create_info::VkPipelineLayoutCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_multisample_state_create_info::VkPipelineMultisampleStateCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_rasterization_state_create_info::VkPipelineRasterizationStateCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_shader_stage_create_info::VkPipelineShaderStageCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkPipelineVertexInputStateCreateInfo, VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_viewport_state_create_info::VkPipelineViewportStateCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_shader_module_create_info::VkShaderModuleCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkExtent2D, VkRect2D, VkViewport};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_pipeline_rendering_create_info::VkPipelineRenderingCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;

use super::{Buffer, TestContext, check};

/// Même disposition que les entrées de `shaders/triangle.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 2],
    color: [f32; 3],
}

/// En octets : `[255, 51, 0]`.
const ORANGE: [f32; 3] = [1.0, 0.2, 0.0];
/// Le fond de l'image.
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

// Dans Vulkan, x va de -1 (gauche) à 1 (droite) et y de -1 (haut) à 1 (bas) : ce triangle pointe vers le bas.
const VERTICES: [Vertex; 3] = [Vertex { position: [-0.5, -0.5], color: ORANGE }, Vertex { position: [0.5, -0.5], color: ORANGE }, Vertex { position: [0.0, 0.5], color: ORANGE }];
const INDICES: [u16; 3] = [0, 1, 2];

pub struct Triangle {
    vertices: Buffer,
    indices: Buffer,
    layout: VkNonDispatchableHandle,
    pipeline: VkNonDispatchableHandle,
}

impl Triangle {
    /// `format` est celui des images dans lesquelles le triangle sera dessiné.
    pub fn new(context: &TestContext, format: VkFormat) -> Self {
        let vertices = Buffer::new(context, size_of_val(&VERTICES) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT);
        vertices.write(&VERTICES);
        let indices = Buffer::new(context, size_of_val(&INDICES) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT);
        indices.write(&INDICES);

        let mut layout = VkNonDispatchableHandle::null();
        check(unsafe { context.vulkan.v1_0().vk_create_pipeline_layout(&context.device, &VkPipelineLayoutCreateInfo::default(), &mut layout) }, "vkCreatePipelineLayout");
        let pipeline = create_pipeline(context, layout, format);
        Self { vertices, indices, layout, pipeline }
    }

    /// Enregistre le dessin. L'image doit être dans la disposition `COLOR_ATTACHMENT_OPTIMAL`.
    pub fn draw(&self, context: &TestContext, commands: &VkHandle, view: VkNonDispatchableHandle, size: VkExtent2D) {
        let vk = context.vulkan.v1_0();

        // Avec dynamic rendering, l'image est donnée ici, sans render pass ni framebuffer.
        let colors = [VkRenderingAttachmentInfo::color(view, BLUE)];
        let rendering_info = VkRenderingInfo::default().render_area(VkRect2D::new(&size)).layer_count(1).color_attachments(&colors);

        unsafe {
            context.vulkan.v1_3().vk_cmd_begin_rendering(commands, &rendering_info);
            vk.vk_cmd_bind_pipeline(commands, VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, self.pipeline);
            vk.vk_cmd_set_viewport(commands, 0, &[VkViewport::from(&size)]);
            vk.vk_cmd_set_scissor(commands, 0, &[VkRect2D::new(&size)]);
            vk.vk_cmd_bind_vertex_buffers(commands, 0, &[self.vertices.handle], &[0]);
            vk.vk_cmd_bind_index_buffer(commands, self.indices.handle, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
            vk.vk_cmd_draw_indexed(commands, INDICES.len() as u32, 1, 0, 0, 0);
            context.vulkan.v1_3().vk_cmd_end_rendering(commands);
        }
    }

    /// Le GPU ne doit plus utiliser le triangle.
    pub fn destroy(self, context: &TestContext) {
        let vk = context.vulkan.v1_0();
        unsafe {
            vk.vk_destroy_pipeline(&context.device, self.pipeline);
            vk.vk_destroy_pipeline_layout(&context.device, self.layout);
        }
        self.indices.destroy(context);
        self.vertices.destroy(context);
    }
}

/// Un pipeline réunit les shaders et tous les réglages du dessin.
fn create_pipeline(context: &TestContext, layout: VkNonDispatchableHandle, format: VkFormat) -> VkNonDispatchableHandle {
    let vk = context.vulkan.v1_0();
    let device = &context.device;

    let vertex_shader = create_shader(context, include_bytes!("../shaders/triangle.vert.spv"));
    let fragment_shader = create_shader(context, include_bytes!("../shaders/triangle.frag.spv"));
    let stages = [
        VkPipelineShaderStageCreateInfo::default().stage(VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT).module(vertex_shader).name(c"main"),
        VkPipelineShaderStageCreateInfo::default().stage(VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT).module(fragment_shader).name(c"main"),
    ];

    // Comment lire un `Vertex` dans le vertex buffer.
    let bindings = [VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }];
    let attributes = [
        VkVertexInputAttributeDescription {
            location: 0,
            binding: 0,
            format: VkFormat::VK_FORMAT_R32G32_SFLOAT,
            offset: std::mem::offset_of!(Vertex, position) as u32,
        },
        VkVertexInputAttributeDescription {
            location: 1,
            binding: 0,
            format: VkFormat::VK_FORMAT_R32G32B32_SFLOAT,
            offset: std::mem::offset_of!(Vertex, color) as u32,
        },
    ];
    let vertex_input = VkPipelineVertexInputStateCreateInfo::default().vertex_binding_descriptions(&bindings).vertex_attribute_descriptions(&attributes);

    let input_assembly = VkPipelineInputAssemblyStateCreateInfo::default(); // une liste de triangles
    let rasterization = VkPipelineRasterizationStateCreateInfo::default().cull_mode(VkCullModeFlags::empty()); // dessine les deux faces : l'ordre des sommets est sans effet
    let multisample = VkPipelineMultisampleStateCreateInfo::default();
    let blend_attachments = [VkPipelineColorBlendAttachmentState::new(false)];
    let color_blend = VkPipelineColorBlendStateCreateInfo::default().attachments(&blend_attachments);

    // Viewport et scissor sont donnés au moment du dessin : le pipeline sert à toutes les tailles d'image.
    let viewport = VkPipelineViewportStateCreateInfo::dynamic();
    let states = [VkDynamicState::VK_DYNAMIC_STATE_VIEWPORT, VkDynamicState::VK_DYNAMIC_STATE_SCISSOR];
    let dynamic = VkPipelineDynamicStateCreateInfo::default().dynamic_states(&states);

    // Remplace le render pass : le pipeline doit connaître le format des images de sortie.
    let formats = [format];
    let mut rendering = VkPipelineRenderingCreateInfo::default().color_attachment_formats(&formats);

    let info = VkGraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport)
        .rasterization_state(&rasterization)
        .multisample_state(&multisample)
        .color_blend_state(&color_blend)
        .dynamic_state(&dynamic)
        .layout(layout)
        .push_next(&mut rendering);

    let mut pipelines = [VkNonDispatchableHandle::null()];
    check(unsafe { vk.vk_create_graphics_pipelines(device, VkNonDispatchableHandle::null(), &[info], &mut pipelines) }, "vkCreateGraphicsPipelines");

    // Le pipeline garde sa propre copie du code : les modules ne servent plus.
    unsafe {
        vk.vk_destroy_shader_module(device, vertex_shader);
        vk.vk_destroy_shader_module(device, fragment_shader);
    }
    pipelines[0]
}

fn create_shader(context: &TestContext, spirv: &[u8]) -> VkNonDispatchableHandle {
    // Vulkan attend des mots de 32 bits alignés, ce que `include_bytes!` ne garantit pas.
    let words: Vec<u32> = spirv.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word)).collect();
    let info = VkShaderModuleCreateInfo::default().code(&words);
    let mut shader = VkNonDispatchableHandle::null();
    check(unsafe { context.vulkan.v1_0().vk_create_shader_module(&context.device, &info, &mut shader) }, "vkCreateShaderModule");
    shader
}
