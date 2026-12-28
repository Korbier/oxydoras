//! Exemple : créer des pipelines avec toolkit, et voir ce que changent leurs réglages.
//!
//! Un pipeline fige la façon de dessiner. Un moteur en a donc plusieurs, ici un pour les objets opaques et un pour les objets
//! transparents, qui partagent le même layout.

mod common;

use std::path::Path;

use common::{ToolkitContext, copy_image_to_buffer};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkDynamicState, VkFormat, VkFrontFace, VkImageLayout, VkVertexInputRate};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkCullModeFlags, VkImageAspectFlags, VkImageUsageFlags, VkShaderStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkPushConstantRange};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
const SHADERS: [(&str, VkShaderStageFlags); 2] =
    [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/depth.vert.spv"), VERTEX), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)];

const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const DEPTH_FORMAT: VkFormat = VkFormat::VK_FORMAT_D32_SFLOAT;
const SIDE: u32 = 64;

const BACKGROUND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// Deux fois le même triangle, vu de face puis de dos : seul l'ordre des sommets change.
const VERTICES: [[f32; 2]; 6] = [[-0.5, -0.5], [0.0, 0.5], [0.5, -0.5], [-0.5, -0.5], [0.5, -0.5], [0.0, 0.5]];
const FRONT: u32 = 0;
const BACK: u32 = 3;

const ORANGE: [f32; 3] = [1.0, 0.2, 0.0];
const GREEN: [f32; 3] = [0.0, 1.0, 0.0];
const PIXEL_ORANGE: [u8; 4] = [255, 51, 0, 255];
const PIXEL_GREEN: [u8; 4] = [0, 255, 0, 255];
const PIXEL_BACKGROUND: [u8; 4] = [0, 0, 255, 255];

/// Un triangle à dessiner : son pipeline, son premier sommet, sa couleur et sa profondeur, de 1 (tout près) à 0 (au loin).
type Draw<'a> = (&'a Pipeline, u32, [f32; 3], f32);

#[test]
fn the_nearest_hides_the_farthest() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let layout = create_layout(&context, &[])?;
    let opaque = create_pipeline(&context, &layout, &PipelineDescription::default())?;
    let no_depth_write = create_pipeline(&context, &layout, &PipelineDescription { depth_write_enable: false, ..Default::default() })?;

    let center = draw(&context, &layout, &[(&opaque, FRONT, ORANGE, 0.75), (&opaque, FRONT, GREEN, 0.25)])?;
    assert_eq!(center, PIXEL_ORANGE, "le second triangle est derrière le premier");

    // Le premier triangle n'a pas laissé sa profondeur : rien n'arrête le second.
    let center = draw(&context, &layout, &[(&no_depth_write, FRONT, ORANGE, 0.75), (&opaque, FRONT, GREEN, 0.25)])?;
    assert_eq!(center, PIXEL_GREEN, "le premier triangle ne cache rien");

    // Mais il respecte celle des autres.
    let center = draw(&context, &layout, &[(&opaque, FRONT, ORANGE, 0.75), (&no_depth_write, FRONT, GREEN, 0.25)])?;
    assert_eq!(center, PIXEL_ORANGE, "le second triangle est derrière le premier");
    Ok(())
}

#[test]
fn back_faces_are_not_drawn() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let layout = create_layout(&context, &[])?;

    let default_pipeline = create_pipeline(&context, &layout, &PipelineDescription::default())?;
    assert_eq!(draw(&context, &layout, &[(&default_pipeline, FRONT, ORANGE, 0.5)])?, PIXEL_ORANGE, "de face");
    assert_eq!(draw(&context, &layout, &[(&default_pipeline, BACK, ORANGE, 0.5)])?, PIXEL_BACKGROUND, "de dos");

    let two_sided = create_pipeline(&context, &layout, &PipelineDescription { cull_mode: VkCullModeFlags::empty(), ..Default::default() })?;
    assert_eq!(draw(&context, &layout, &[(&two_sided, BACK, ORANGE, 0.5)])?, PIXEL_ORANGE, "de dos, sans tri des faces");
    Ok(())
}

/// Un seul pipeline suffit pour les objets normaux, à deux faces et en miroir : le command buffer choisit au moment de dessiner.
#[test]
fn faces_can_change_between_two_draws() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let layout = create_layout(&context, &[])?;
    let dynamic_states = [VkDynamicState::VK_DYNAMIC_STATE_VIEWPORT, VkDynamicState::VK_DYNAMIC_STATE_SCISSOR, VkDynamicState::VK_DYNAMIC_STATE_CULL_MODE, VkDynamicState::VK_DYNAMIC_STATE_FRONT_FACE];
    let pipeline = create_pipeline(&context, &layout, &PipelineDescription { dynamic_states: &dynamic_states, ..Default::default() })?;
    let show = |cull_mode, front_face, first_vertex| {
        draw_with(&context, &layout, &[(&pipeline, first_vertex, ORANGE, 0.5)], |commands| {
            commands.set_cull_mode(cull_mode);
            commands.set_front_face(front_face);
        })
    };
    let (hide_back, hide_nothing) = (VkCullModeFlags::VK_CULL_MODE_BACK_BIT, VkCullModeFlags::empty());
    let (usual, mirrored) = (VkFrontFace::VK_FRONT_FACE_COUNTER_CLOCKWISE, VkFrontFace::VK_FRONT_FACE_CLOCKWISE);
    assert_eq!(show(hide_back, usual, FRONT)?, PIXEL_ORANGE);
    assert_eq!(show(hide_back, usual, BACK)?, PIXEL_BACKGROUND);
    assert_eq!(show(hide_nothing, usual, BACK)?, PIXEL_ORANGE);
    assert_eq!(show(hide_back, mirrored, BACK)?, PIXEL_ORANGE, "un miroir échange l'avant et l'arrière");
    assert_eq!(show(hide_back, mirrored, FRONT)?, PIXEL_BACKGROUND);
    Ok(())
}

/// Les sets du layout sont ceux que les shaders pourront lire. Ceux de ce fichier n'en lisent aucun, ce qui est permis.
#[test]
fn a_layout_describes_the_shader_resources() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let binding = VkDescriptorSetLayoutBinding::default().binding(0).descriptor_type(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER).descriptor_count(1).stage_flags(VERTEX);
    let camera = DescriptorSetLayout::new(&context.device, &[binding])?;

    let layout = create_layout(&context, &[&camera])?;
    let pipeline = create_pipeline(&context, &layout, &PipelineDescription::default())?;
    assert_eq!(draw(&context, &layout, &[(&pipeline, FRONT, ORANGE, 0.5)])?, PIXEL_ORANGE);
    Ok(())
}

#[test]
fn rejects_an_inconsistent_description() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let layout = create_layout(&context, &[])?;

    // Deux états pour une seule image de couleur.
    let states = [VkPipelineColorBlendAttachmentState::default(), VkPipelineColorBlendAttachmentState::with_blending()];
    let error = create_pipeline(&context, &layout, &PipelineDescription { color_blend_attachment_states: &states, ..Default::default() }).unwrap_err();
    assert!(matches!(error, VkError::PipelineBlendStatesMismatch { format_count: 1, blend_state_count: 2 }), "{error}");

    // Le premier shader est déjà créé quand le second manque : il est détruit, sinon les validation layers le signaleraient.
    let shaders = [(Path::new(SHADERS[0].0), SHADERS[0].1), (Path::new("missing.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)];
    let error = Pipeline::new(&context.device, &layout, &PipelineDescription { shaders: &shaders, ..Default::default() }).unwrap_err();
    assert!(matches!(&error, VkError::ShaderModuleFileError { path, .. } if path.ends_with("missing.spv")), "{error}");

    // Un shader déjà en mémoire est vérifié aussi, même tronqué au milieu d'un mot.
    for source in [&b"pas du SPIR-V..."[..], &[3, 2, 35]] {
        let error = Pipeline::new(&context.device, &layout, &PipelineDescription { embedded_shaders: &[(source, VERTEX)], ..Default::default() }).unwrap_err();
        assert!(matches!(error, VkError::ShaderModuleInvalidSpirv), "{error}");
    }
    Ok(())
}

/// La couleur et la profondeur du triangle passent par une push constant de quatre nombres.
fn create_layout(context: &ToolkitContext, set_layouts: &[&DescriptorSetLayout]) -> Result<PipelineLayout, VkError> {
    let range = VkPushConstantRange { stage_flags: VERTEX, offset: 0, size: size_of::<[f32; 4]>() as u32 };
    PipelineLayout::new(&context.device, &PipelineLayoutDescription { set_layouts, push_constant_ranges: &[range] })
}

/// Complète `settings` avec ce que tous les pipelines de ce fichier ont en commun.
fn create_pipeline(context: &ToolkitContext, layout: &PipelineLayout, settings: &PipelineDescription) -> Result<Pipeline, VkError> {
    let description = PipelineDescription {
        shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
        vertex_input_binding_description: &[VkVertexInputBindingDescription {
            binding: 0,
            stride: size_of_val(&VERTICES[0]) as u32,
            input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
        }],
        vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0)],
        rendering_color_attachment_formats: &[FORMAT],
        rendering_depth_attachment_format: DEPTH_FORMAT,
        ..*settings
    };
    Pipeline::new(&context.device, layout, &description)
}

/// Dessine les triangles dans l'ordre, et renvoie le pixel au centre de l'image.
fn draw(context: &ToolkitContext, layout: &PipelineLayout, draws: &[Draw]) -> Result<[u8; 4], VkError> {
    draw_with(context, layout, draws, |_| {})
}

/// Comme [`draw`], avec des commandes de plus avant le premier triangle.
fn draw_with(context: &ToolkitContext, layout: &PipelineLayout, draws: &[Draw], prepare: impl Fn(&CommandBuffer)) -> Result<[u8; 4], VkError> {
    let device = &context.device;
    let size = VkExtent2D::new(SIDE, SIDE);

    let mut vertices = Buffer::new(device, &BufferDescription::new(size_of_val(&VERTICES) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT), MemoryAccess::CpuWrite)?;
    vertices.map_and_write(&VERTICES)?;

    let create_image = |format, usage| Image::new(device, &ImageDescription { format, extent: VkExtent3D::from(size), usage, ..Default::default() }, MemoryAccess::Gpu);
    let color = create_image(FORMAT, VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT)?;
    let depth = create_image(DEPTH_FORMAT, VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT)?;
    let mut readback = Buffer::new(device, &BufferDescription::new(u64::from(SIDE * SIDE * 4), VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;

    context.execute(|commands| {
        commands.transition_image_layout(&color, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.transition_image_layout(&depth, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

        commands.begin_rendering(&size, Some(VkRenderingAttachmentInfo::depth(depth.image_view()?.handle())), &[VkRenderingAttachmentInfo::color(color.image_view()?.handle(), BACKGROUND)]);
        commands.set_viewport_and_scissor(&size);
        prepare(commands);
        commands.bind_vertex_buffers(0, &[(&vertices, 0)]);
        for (pipeline, first_vertex, [r, g, b], depth) in draws {
            commands.bind_graphic_pipeline(pipeline);
            commands.push_constants(layout, VERTEX, 0, &[*r, *g, *b, *depth]);
            commands.draw(3, 1, *first_vertex, 0);
        }
        commands.end_rendering();

        commands.transition_image_layout(&color, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::from(size),
            ..Default::default()
        };
        copy_image_to_buffer(context.instance.raw().vulkan(), &context.instance.raw().handle(), &commands.handle(), color.handle(), readback.handle(), &region);
        Ok(())
    })?;

    readback.map()?;
    let center = (SIDE / 2 * SIDE + SIDE / 2) as usize;
    Ok(readback.read()?.as_chunks::<4>().0[center])
}
