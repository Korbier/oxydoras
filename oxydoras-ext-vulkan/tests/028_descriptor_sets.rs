//! Exemple : donner des buffers et des textures aux shaders, avec les descriptor sets de toolkit.
//!
//! Le shader multiplie une teinte, lue dans un uniform buffer (binding 0), par la seconde texture d'un tableau (binding 2).

mod common;

use std::path::Path;

use common::{ToolkitContext, copy_image_to_buffer};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkFormat, VkImageLayout, VkVertexInputRate};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkShaderStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferImageCopy, VkDescriptorPoolSize, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkPushConstantRange};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::{DescriptorResource, DescriptorSetLinkable};
use oxydoras_ext_vulkan::toolkit::image::sampler::{Sampler, SamplerDescription};
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const SHADERS: [(&str, VkShaderStageFlags); 2] = [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/depth.vert.spv"), VERTEX), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/texture.frag.spv"), FRAGMENT)];

const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const SIDE: u32 = 16;

/// Les numéros des bindings, dans le shader.
const TINT: u32 = 0;
const TEXTURES: u32 = 2;

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const PIXEL_WHITE: [u8; 4] = [255; 4];
const PIXEL_YELLOW: [u8; 4] = [255, 255, 0, 255];
const PIXEL_BLUE: [u8; 4] = [0, 0, 255, 255];
const PIXEL_BLACK: [u8; 4] = [0, 0, 0, 255];
const PIXEL_RED: [u8; 4] = [255, 0, 0, 255];
const PIXEL_GREEN: [u8; 4] = [0, 255, 0, 255];

/// Un type du moteur, que toolkit ne connaît pas. `DescriptorSetLinkable` suffit pour le lier comme un buffer.
struct Texture {
    image: Image,
    sampler: Sampler,
}

impl DescriptorSetLinkable for Texture {
    fn descriptor_resource(&self) -> Result<DescriptorResource<'_>, VkError> {
        DescriptorResource::texture(&self.image, &self.sampler)
    }
}

#[test]
fn the_shader_reads_a_buffer_and_a_texture() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let layout = DescriptorSetLayout::new(&context.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER))?;
    let renderer = Renderer::new(&context, &layout)?;
    let pool = DescriptorPool::new(&context.device, &DescriptorPoolDescription::default())?;

    let (red, green) = (create_uniform(&context, &[RED])?, create_uniform(&context, &[GREEN])?);
    let (yellow, blue) = (create_texture(&context, PIXEL_YELLOW)?, create_texture(&context, PIXEL_BLUE)?);

    // Un seul layout pour les deux sets.
    let first = pool.allocate_descriptor_set(&layout)?;
    first.link(TINT, &red)?;
    first.link_array(TEXTURES, 0, &blue)?;
    first.link_array(TEXTURES, 1, &yellow)?;

    let second = pool.allocate_descriptor_set(&layout)?;
    second.link(TINT, &green)?;
    second.link_array(TEXTURES, 0, &yellow)?;
    second.link_array(TEXTURES, 1, &blue)?;

    // Les sets gardent en vie ce dont ils ont besoin.
    drop(pool);
    drop(layout);

    assert_eq!(renderer.draw(&first, &[])?, PIXEL_RED, "rouge x jaune");
    assert_eq!(renderer.draw(&second, &[])?, PIXEL_BLACK, "vert x bleu");

    // Le GPU a fini : le set peut changer.
    second.link_array(TEXTURES, 1, &yellow)?;
    assert_eq!(renderer.draw(&second, &[])?, PIXEL_GREEN, "vert x jaune");
    Ok(())
}

/// Un seul buffer pour les paramètres de tous les objets, et un seul set : le décalage se donne au moment du dessin.
#[test]
fn a_dynamic_offset_selects_the_part_of_the_buffer() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let layout = DescriptorSetLayout::new(&context.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC))?;
    let renderer = Renderer::new(&context, &layout)?;

    let pool_sizes = [
        VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC, descriptor_count: 1 },
        VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, descriptor_count: 2 },
    ];
    let pool = DescriptorPool::new(&context.device, &DescriptorPoolDescription { max_sets: 1, pool_sizes: &pool_sizes, ..Default::default() })?;

    // 256 octets entre deux teintes : aucun GPU ne demande un alignement plus grand.
    let mut tints = [[0.0; 4]; 17];
    (tints[0], tints[16]) = (RED, GREEN);
    let buffer = create_uniform(&context, &tints)?;
    let white = create_texture(&context, PIXEL_WHITE)?;

    // Une seule teinte est visible à la fois, d'où la partie de buffer plutôt que le buffer entier.
    let set = pool.allocate_descriptor_set(&layout)?;
    set.link(TINT, &DescriptorResource::Buffer { buffer: &buffer, offset: 0, size: size_of_val(&RED) as u64 })?;
    set.link_array(TEXTURES, 0, &white)?;
    set.link_array(TEXTURES, 1, &white)?;

    assert_eq!(renderer.draw(&set, &[0])?, PIXEL_RED);
    assert_eq!(renderer.draw(&set, &[256])?, PIXEL_GREEN);
    Ok(())
}

/// En bindless, une texture que le shader ne lit pas peut manquer, et le set peut changer après avoir été lié aux commandes.
#[test]
fn bindless_accepts_empty_slots_and_changes() -> Result<(), VkError> {
    let context = ToolkitContext::with_options(&DeviceDescription { use_bindless_descriptor: true, ..Default::default() })?;
    let layout = DescriptorSetLayout::bindless(&context.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER))?;
    let renderer = Renderer::new(&context, &layout)?;
    let pool = DescriptorPool::new(&context.device, &DescriptorPoolDescription { update_after_bind: true, ..Default::default() })?;

    let red = create_uniform(&context, &[RED])?;
    let (yellow, blue) = (create_texture(&context, PIXEL_YELLOW)?, create_texture(&context, PIXEL_BLUE)?);

    let set = pool.allocate_descriptor_set(&layout)?;
    set.link(TINT, &red)?;
    set.link_array(TEXTURES, 1, &blue)?; // rien à l'élément 0

    let pixel = renderer.draw_then(&set, &[], || set.link_array(TEXTURES, 1, &yellow))?;
    assert_eq!(pixel, PIXEL_RED, "la texture jaune a remplacé la bleue avant l'envoi");
    Ok(())
}

#[test]
fn rejects_an_unsuitable_link() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let layout = DescriptorSetLayout::new(&context.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER))?;
    let pool = DescriptorPool::new(&context.device, &DescriptorPoolDescription::default())?;
    let set = pool.allocate_descriptor_set(&layout)?;
    let (red, blue) = (create_uniform(&context, &[RED])?, create_texture(&context, PIXEL_BLUE)?);

    // Le layout a deux bindings, mais leurs numéros sont 0 et 2.
    assert!(matches!(set.link(1, &red), Err(VkError::DescriptorSetBindingNotFound { binding: 1 })));
    assert!(matches!(set.link_array(TEXTURES, 2, &blue), Err(VkError::DescriptorSetElementOutOfBounds { binding: TEXTURES, array_element: 2, descriptor_count: 2 })));
    assert!(matches!(set.link(TEXTURES, &red), Err(VkError::DescriptorSetTypeMismatch { binding: TEXTURES, .. })));
    let error = set.link(TINT, &blue).unwrap_err();
    assert!(matches!(error, VkError::DescriptorSetTypeMismatch { binding: TINT, .. }));
    assert!(error.to_string().contains("VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER"), "{error}");

    // Une partie du buffer, qui fait 16 octets, doit y tenir et ne pas être vide.
    for (offset, size) in [(0, 17), (16, 1), (0, 0), (u64::MAX, 16)] {
        let part = DescriptorResource::Buffer { buffer: &red, offset, size };
        let error = set.link(TINT, &part).unwrap_err();
        assert!(matches!(error, VkError::DescriptorSetInvalidBufferRange { binding: TINT, buffer_size: 16, .. }), "{error}");
    }

    // Vulkan interdit de donner une vue à une image qui ne sert qu'à des copies.
    let copy = Texture {
        image: create_image(&context, VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT)?,
        sampler: Sampler::new(&context.device, &SamplerDescription::default())?,
    };
    assert!(matches!(set.link(TEXTURES, &copy), Err(VkError::ImageNoDefaultView)));
    Ok(())
}

#[test]
fn a_pool_is_reusable_once_its_sets_are_gone() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let layout = DescriptorSetLayout::new(&context.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER))?;
    let mut pool = DescriptorPool::new(&context.device, &DescriptorPoolDescription { max_sets: 1, ..Default::default() })?;

    let set = pool.allocate_descriptor_set(&layout)?;
    assert!(matches!(pool.reset(), Err(VkError::DescriptorPoolStillInUse)));

    // Le pool n'a qu'une place : sans `reset`, la suite demanderait un set de trop.
    drop(set);
    for _ in 0..3 {
        pool.reset()?;
        pool.allocate_descriptor_set(&layout)?;
    }
    Ok(())
}

fn bindings(tint_type: VkDescriptorType) -> [VkDescriptorSetLayoutBinding<'static>; 2] {
    [VkDescriptorSetLayoutBinding::new(TINT, tint_type, FRAGMENT), VkDescriptorSetLayoutBinding::new(TEXTURES, VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, FRAGMENT).descriptor_count(2)]
}

fn create_uniform(context: &ToolkitContext, tints: &[[f32; 4]]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(&context.device, &BufferDescription::new(size_of_val(tints) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT), MemoryAccess::CpuWrite)?;
    buffer.map_and_write(tints)?;
    Ok(buffer)
}

fn create_image(context: &ToolkitContext, usage: VkImageUsageFlags) -> Result<Image, VkError> {
    Image::new(&context.device, &ImageDescription { format: FORMAT, extent: VkExtent3D::from(VkExtent2D::new(SIDE, SIDE)), usage, ..Default::default() }, MemoryAccess::Gpu)
}

/// Une texture d'une seule couleur, prête à être lue par un shader.
fn create_texture(context: &ToolkitContext, color: [u8; 4]) -> Result<Texture, VkError> {
    let pixels = [color; (SIDE * SIDE) as usize];
    let mut source = Buffer::new(&context.device, &BufferDescription::new(size_of_val(&pixels) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::CpuWrite)?;
    source.map_and_write(&pixels)?;

    let image = create_image(context, VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT)?;
    context.execute(|commands| {
        commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);
        commands.transfer_buffer_to_image(&source, &image)?;
        commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
        Ok(())
    })?;
    Ok(Texture { image, sampler: Sampler::new(&context.device, &SamplerDescription::default())? })
}

/// De quoi dessiner un triangle avec un descriptor set.
struct Renderer<'a> {
    context: &'a ToolkitContext,
    layout: PipelineLayout,
    pipeline: Pipeline,
    vertices: Buffer,
}

impl<'a> Renderer<'a> {
    fn new(context: &'a ToolkitContext, set_layout: &DescriptorSetLayout) -> Result<Self, VkError> {
        // Le vertex shader est celui de `027_pipeline.rs`, qui attend une couleur et une profondeur.
        let range = VkPushConstantRange { stage_flags: VERTEX, offset: 0, size: size_of::<[f32; 4]>() as u32 };
        let layout = PipelineLayout::new(&context.device, &PipelineLayoutDescription { set_layouts: &[set_layout], push_constant_ranges: &[range] })?;

        let triangle: [[f32; 2]; 3] = [[-1.0, -1.0], [0.0, 1.0], [1.0, -1.0]];
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[VkVertexInputBindingDescription {
                binding: 0,
                stride: size_of_val(&triangle[0]) as u32,
                input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
            }],
            vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0)],
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        let pipeline = Pipeline::new(&context.device, &layout, &description)?;

        let mut vertices = Buffer::new(&context.device, &BufferDescription::new(size_of_val(&triangle) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT), MemoryAccess::CpuWrite)?;
        vertices.map_and_write(&triangle)?;
        Ok(Self { context, layout, pipeline, vertices })
    }

    /// Renvoie le pixel au centre de l'image.
    fn draw(&self, set: &DescriptorSet, offsets: &[u32]) -> Result<[u8; 4], VkError> {
        self.draw_then(set, offsets, || Ok(()))
    }

    /// Appelle `before_submit` quand les commandes sont enregistrées, mais pas encore envoyées.
    fn draw_then(&self, set: &DescriptorSet, offsets: &[u32], before_submit: impl FnOnce() -> Result<(), VkError>) -> Result<[u8; 4], VkError> {
        let size = VkExtent2D::new(SIDE, SIDE);
        let image = create_image(self.context, VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT)?;
        let mut readback = Buffer::new(&self.context.device, &BufferDescription::new(u64::from(SIDE * SIDE * 4), VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;

        self.context.execute(|commands| {
            commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
            commands.begin_rendering(&size, None, &[VkRenderingAttachmentInfo::color(image.image_view()?.handle(), [1.0; 4])]);
            commands.set_viewport_and_scissor(&size);
            commands.bind_graphic_pipeline(&self.pipeline);
            commands.bind_graphic_descriptor_sets(&self.layout, 0, &[set], offsets);
            commands.bind_vertex_buffers(0, &[(&self.vertices, 0)]);
            commands.push_constants(&self.layout, VERTEX, 0, &[0.0f32; 4]);
            commands.draw(3, 1, 0, 0);
            commands.end_rendering();

            commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
            let region = VkBufferImageCopy {
                image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
                image_extent: VkExtent3D::from(size),
                ..Default::default()
            };
            copy_image_to_buffer(self.context.instance.raw().vulkan(), &self.context.instance.raw().handle(), &commands.handle(), image.handle(), readback.handle(), &region);
            before_submit()
        })?;

        readback.map()?;
        let center = (SIDE / 2 * SIDE + SIDE / 2) as usize;
        Ok(readback.read()?.as_chunks::<4>().0[center])
    }
}
