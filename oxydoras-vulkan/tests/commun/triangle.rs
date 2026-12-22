//! Le dessin d'un triangle indexé avec dynamic rendering. Le test `triangle.rs` en vérifie les pixels, et
//! l'exemple `triangle` l'affiche dans une fenêtre.

use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{
    VkDynamicState, VkFormat, VkIndexType, VkPipelineBindPoint, VkVertexInputRate,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{
    VkBufferUsageFlags, VkCullModeFlags, VkShaderStageFlags,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_graphics_pipeline_create_info::VkGraphicsPipelineCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_state_create_info::VkPipelineColorBlendStateCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_dynamic_state_create_info::VkPipelineDynamicStateCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_input_assembly_state_create_info::VkPipelineInputAssemblyStateCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_layout_create_info::VkPipelineLayoutCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_multisample_create_info::VkPipelineMultisampleCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_rasterization_state_create_info::VkPipelineRasterizationStateCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_shader_stage_create_info::VkPipelineShaderStageCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{
    VkPipelineVertexInputStateCreateInfo, VkVertexInputAttributeDescription, VkVertexInputBindingDescription,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_viewport_state_create_info::VkPipelineViewportStateCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_shader_module_create_info::VkShaderModuleCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkExtent2D, VkRect2D, VkViewport};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_pipeline_rendering_create_info::VkPipelineRenderingCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;

use super::{Buffer, Contexte, verifier};

/// Même disposition que les entrées de `shaders/triangle.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Sommet {
    position: [f32; 2],
    couleur: [f32; 3],
}

/// En octets : `[255, 51, 0]`.
const ORANGE: [f32; 3] = [1.0, 0.2, 0.0];
/// Le fond de l'image.
const BLEU: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

// Dans Vulkan, x va de -1 (gauche) à 1 (droite) et y de -1 (haut) à 1 (bas) : ce triangle pointe vers le bas.
const SOMMETS: [Sommet; 3] = [
    Sommet { position: [-0.5, -0.5], couleur: ORANGE },
    Sommet { position: [0.5, -0.5], couleur: ORANGE },
    Sommet { position: [0.0, 0.5], couleur: ORANGE },
];
const INDICES: [u16; 3] = [0, 1, 2];

pub struct Triangle {
    sommets: Buffer,
    indices: Buffer,
    layout: VkNonDispatchableHandle,
    pipeline: VkNonDispatchableHandle,
}

impl Triangle {
    /// `format` est celui des images dans lesquelles le triangle sera dessiné.
    pub fn new(contexte: &Contexte, format: VkFormat) -> Self {
        let sommets =
            Buffer::new(contexte, size_of_val(&SOMMETS) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT);
        sommets.ecrire(&SOMMETS);
        let indices =
            Buffer::new(contexte, size_of_val(&INDICES) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT);
        indices.ecrire(&INDICES);

        let mut layout = VkNonDispatchableHandle::null();
        verifier(
            contexte.vulkan.v1_0().vk_create_pipeline_layout(
                &contexte.device,
                &VkPipelineLayoutCreateInfo::default(),
                &mut layout,
            ),
            "vkCreatePipelineLayout",
        );
        let pipeline = creer_pipeline(contexte, layout, format);
        Self { sommets, indices, layout, pipeline }
    }

    /// Enregistre le dessin. L'image doit être dans la disposition `COLOR_ATTACHMENT_OPTIMAL`.
    pub fn dessiner(
        &self,
        contexte: &Contexte,
        commandes: &VkHandle,
        view: VkNonDispatchableHandle,
        taille: VkExtent2D,
    ) {
        let vk = contexte.vulkan.v1_0();

        // Avec dynamic rendering, l'image est donnée ici, sans render pass ni framebuffer.
        let couleurs = [VkRenderingAttachmentInfo::color(view, BLEU)];
        let rendu = VkRenderingInfo::default()
            .render_area(VkRect2D::new(&taille))
            .layer_count(1)
            .color_attachments(&couleurs);
        contexte.vulkan.v1_3().vk_cmd_begin_rendering(commandes, &rendu);
        vk.vk_cmd_bind_pipeline(commandes, VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, self.pipeline);
        vk.vk_cmd_set_viewport(commandes, 0, 1, &[VkViewport::from(&taille)]);
        vk.vk_cmd_set_scissor(commandes, 0, 1, &[VkRect2D::new(&taille)]);
        vk.vk_cmd_bind_vertex_buffer(commandes, 0, 1, &[self.sommets.handle], &[0]);
        vk.vk_cmd_bind_index_buffer(commandes, self.indices.handle, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        vk.vk_cmd_draw_indexed(commandes, INDICES.len() as u32, 1, 0, 0, 0);
        contexte.vulkan.v1_3().vk_cmd_end_rendering(commandes);
    }

    /// Le GPU ne doit plus utiliser le triangle.
    pub fn detruire(self, contexte: &Contexte) {
        let vk = contexte.vulkan.v1_0();
        vk.vk_destroy_pipeline(&contexte.device, self.pipeline);
        vk.vk_destroy_pipeline_layout(&contexte.device, self.layout);
        self.indices.detruire(contexte);
        self.sommets.detruire(contexte);
    }
}

/// Un pipeline réunit les shaders et tous les réglages du dessin.
fn creer_pipeline(contexte: &Contexte, layout: VkNonDispatchableHandle, format: VkFormat) -> VkNonDispatchableHandle {
    let vk = contexte.vulkan.v1_0();
    let device = &contexte.device;

    let vertex_shader = creer_shader(contexte, include_bytes!("../shaders/triangle.vert.spv"));
    let fragment_shader = creer_shader(contexte, include_bytes!("../shaders/triangle.frag.spv"));
    let stages = [
        VkPipelineShaderStageCreateInfo::default()
            .stage(VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT)
            .module(vertex_shader)
            .name(c"main"),
        VkPipelineShaderStageCreateInfo::default()
            .stage(VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)
            .module(fragment_shader)
            .name(c"main"),
    ];

    // Comment lire un `Sommet` dans le vertex buffer.
    let bindings = [VkVertexInputBindingDescription {
        binding: 0,
        stride: size_of::<Sommet>() as u32,
        input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
    }];
    let attributs = [
        VkVertexInputAttributeDescription {
            location: 0,
            binding: 0,
            format: VkFormat::VK_FORMAT_R32G32_SFLOAT,
            offset: std::mem::offset_of!(Sommet, position) as u32,
        },
        VkVertexInputAttributeDescription {
            location: 1,
            binding: 0,
            format: VkFormat::VK_FORMAT_R32G32B32_SFLOAT,
            offset: std::mem::offset_of!(Sommet, couleur) as u32,
        },
    ];
    let vertex_input = VkPipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&bindings)
        .vertex_attribute_descriptions(&attributs);

    let input_assembly = VkPipelineInputAssemblyStateCreateInfo::default(); // une liste de triangles
    let rasterization = VkPipelineRasterizationStateCreateInfo {
        cull_mode: VkCullModeFlags::empty(), // dessine les deux faces : l'ordre des sommets est sans effet
        ..Default::default()
    };
    let multisample = VkPipelineMultisampleCreateInfo::default();
    let blend_attachments = [VkPipelineColorBlendAttachmentState::new(false)];
    let color_blend = VkPipelineColorBlendStateCreateInfo::default().attachments(&blend_attachments);

    // Viewport et scissor sont donnés au moment du dessin : le pipeline sert à toutes les tailles d'image.
    let viewport = VkPipelineViewportStateCreateInfo::dynamic();
    let etats = [VkDynamicState::VK_DYNAMIC_STATE_VIEWPORT, VkDynamicState::VK_DYNAMIC_STATE_SCISSOR];
    let dynamic = VkPipelineDynamicStateCreateInfo::default().dynamic_states(&etats);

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
    vk.vk_create_graphics_pipelines(device, &[info], &mut pipelines);
    assert!(!pipelines[0].is_null(), "échec : vkCreateGraphicsPipelines");

    // Le pipeline garde sa propre copie du code : les modules ne servent plus.
    vk.vk_destroy_shader_module(device, vertex_shader);
    vk.vk_destroy_shader_module(device, fragment_shader);
    pipelines[0]
}

fn creer_shader(contexte: &Contexte, spirv: &[u8]) -> VkNonDispatchableHandle {
    // Vulkan attend des mots de 32 bits alignés, ce que `include_bytes!` ne garantit pas.
    let mots: Vec<u32> =
        spirv.chunks_exact(4).map(|mot| u32::from_le_bytes([mot[0], mot[1], mot[2], mot[3]])).collect();
    let info = VkShaderModuleCreateInfo::default().code(&mots);
    let mut shader = VkNonDispatchableHandle::null();
    verifier(
        contexte.vulkan.v1_0().vk_create_shader_module(&contexte.device, &info, &mut shader),
        "vkCreateShaderModule",
    );
    shader
}
