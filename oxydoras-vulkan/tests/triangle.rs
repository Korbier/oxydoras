//! Exemple : dessiner un triangle indexé avec dynamic rendering, sans fenêtre, puis vérifier ses pixels.

mod commun;

use commun::{Buffer, Contexte, Image, verifier};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{
    VkDynamicState, VkFormat, VkImageLayout, VkIndexType, VkPipelineBindPoint, VkVertexInputRate,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{
    VkAccessFlags, VkBufferUsageFlags, VkCullModeFlags, VkDependencyFlags, VkPipelineStageFlags, VkShaderStageFlags,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_graphics_pipeline_create_info::VkGraphicsPipelineCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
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

/// Même disposition que les entrées de `shaders/triangle.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Sommet {
    position: [f32; 2],
    couleur: [f32; 3],
}

const ORANGE: [f32; 3] = [1.0, 0.2, 0.0];
const BLEU: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

// Dans Vulkan, x va de -1 (gauche) à 1 (droite) et y de -1 (haut) à 1 (bas) : ce triangle pointe vers le bas.
const SOMMETS: [Sommet; 3] = [
    Sommet { position: [-0.5, -0.5], couleur: ORANGE },
    Sommet { position: [0.5, -0.5], couleur: ORANGE },
    Sommet { position: [0.0, 0.5], couleur: ORANGE },
];
const INDICES: [u16; 3] = [0, 1, 2];

#[test]
fn dessine_un_triangle() {
    let contexte = Contexte::new();
    let vk = contexte.vulkan.v1_0();
    let device = &contexte.device;

    let image = Image::new(&contexte, VkExtent2D::new(64, 64));
    let sommets =
        Buffer::new(&contexte, size_of_val(&SOMMETS) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT);
    sommets.ecrire(&SOMMETS);
    let indices =
        Buffer::new(&contexte, size_of_val(&INDICES) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT);
    indices.ecrire(&INDICES);

    let mut layout = VkNonDispatchableHandle::null();
    verifier(
        vk.vk_create_pipeline_layout(device, &VkPipelineLayoutCreateInfo::default(), &mut layout),
        "vkCreatePipelineLayout",
    );
    let pipeline = creer_pipeline(&contexte, layout);

    contexte.executer(|commandes| {
        // Une image neuve n'a pas de disposition : la barrière la prépare pour le rendu.
        let mut vers_rendu = VkImageMemoryBarrier::transition_layout(
            image.handle,
            Image::FORMAT,
            1,
            1,
            VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
        );
        vers_rendu.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
        vk.vk_cmd_pipeline_barrier(
            commandes,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkDependencyFlags::empty(),
            &[],
            &[],
            &[vers_rendu],
        );

        // Avec dynamic rendering, l'image est donnée ici, sans render pass ni framebuffer.
        let couleurs = [VkRenderingAttachmentInfo::color(image.view, BLEU)];
        let rendu = VkRenderingInfo::default()
            .render_area(VkRect2D::new(&image.taille))
            .layer_count(1)
            .color_attachments(&couleurs);
        contexte.vulkan.v1_3().vk_cmd_begin_rendering(commandes, &rendu);
        vk.vk_cmd_bind_pipeline(commandes, VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline);
        vk.vk_cmd_set_viewport(commandes, 0, 1, &[VkViewport::from(&image.taille)]);
        vk.vk_cmd_set_scissor(commandes, 0, 1, &[VkRect2D::new(&image.taille)]);
        vk.vk_cmd_bind_vertex_buffer(commandes, 0, 1, &[sommets.handle], &[0]);
        vk.vk_cmd_bind_index_buffer(commandes, indices.handle, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        vk.vk_cmd_draw_indexed(commandes, INDICES.len() as u32, 1, 0, 0, 0);
        contexte.vulkan.v1_3().vk_cmd_end_rendering(commandes);

        // Le rendu doit être terminé avant que `lire_pixels` copie l'image.
        let mut vers_copie = VkImageMemoryBarrier::transition_layout(
            image.handle,
            Image::FORMAT,
            1,
            1,
            VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
        );
        vers_copie.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
        vers_copie.dst_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT;
        vk.vk_cmd_pipeline_barrier(
            commandes,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT,
            VkDependencyFlags::empty(),
            &[],
            &[],
            &[vers_copie],
        );
    });

    let pixels = image.lire_pixels(&contexte);
    let pixel = |x: usize, y: usize| pixels[y * image.taille.width() as usize + x];
    let (orange, bleu) = ([255, 51, 0, 255], [0, 0, 255, 255]);
    assert_eq!(pixel(32, 32), orange, "centre du triangle");
    assert_eq!(pixel(20, 20), orange, "coin haut gauche du triangle");
    assert_eq!(pixel(20, 44), bleu, "à gauche de la pointe du bas");
    assert_eq!(pixel(0, 0), bleu, "coin de l'image");
    assert_eq!(pixel(63, 63), bleu, "coin de l'image");

    vk.vk_destroy_pipeline(device, pipeline);
    vk.vk_destroy_pipeline_layout(device, layout);
    indices.detruire(&contexte);
    sommets.detruire(&contexte);
    image.detruire(&contexte);
}

/// Un pipeline réunit les shaders et tous les réglages du dessin.
fn creer_pipeline(contexte: &Contexte, layout: VkNonDispatchableHandle) -> VkNonDispatchableHandle {
    let vk = contexte.vulkan.v1_0();
    let device = &contexte.device;

    let vertex_shader = creer_shader(contexte, include_bytes!("shaders/triangle.vert.spv"));
    let fragment_shader = creer_shader(contexte, include_bytes!("shaders/triangle.frag.spv"));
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
    let formats = [Image::FORMAT];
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
