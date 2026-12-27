//! Exemple : dessiner avec la profondeur que donne le moteur, pour que ce qui est près cache ce qui est loin.
//!
//! Le `Renderer` dessine dans sa propre image de couleur, que le test peut relire. La profondeur, elle, vient de `RenderFrame::depth`.

mod common;

use std::path::Path;
use std::rc::Rc;

use common::vulkan::{copy_image_to_buffer, load_vulkan};
use common::{assert_no_validation_message, create_context};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::rendering::{Presenter, PresenterDescription, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{
    VkAccessFlags, VkBufferImageCopy, VkBufferUsageFlags, VkExtent2D, VkExtent3D, VkFormat, VkHandle, VkImageAspectFlags, VkImageLayout, VkImageSubresourceLayers, VkImageUsageFlags, VkPipelineStageFlags, VkPushConstantRange,
    VkRenderingAttachmentInfo, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate, VkVulkan,
};

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
/// Un triangle dont la couleur et la profondeur sont des push constants. Partagés avec les tests d'`oxydoras-ext-vulkan`.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-ext-vulkan/tests/shaders/depth.vert.spv"), VERTEX),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-ext-vulkan/tests/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];
const TRIANGLE: [[f32; 2]; 3] = [[-1.0, -1.0], [0.0, 1.0], [1.0, -1.0]];
const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;

/// Une couleur, puis une profondeur : 1 tout près, 0 au plus loin.
const NEAR_RED: [f32; 4] = [1.0, 0.0, 0.0, 0.75];
const FAR_GREEN: [f32; 4] = [0.0, 1.0, 0.0, 0.25];

/// La plus grande image de ces tests.
const MAX_SIZE: u64 = 128 * 96 * 4;

struct DepthRenderer {
    // Pour relire l'image, avec une fonction que toolkit n'a pas.
    vulkan: VkVulkan,
    instance: VkHandle,

    layout: PipelineLayout,
    pipeline: Pipeline,
    vertices: Buffer,
    color: Image,
    result: Rc<Buffer>,
}

impl DepthRenderer {
    fn new(context: &RenderContext, instance: VkHandle, result: Rc<Buffer>) -> Result<Self, VkError> {
        let range = VkPushConstantRange { stage_flags: VERTEX, offset: 0, size: size_of::<[f32; 4]>() as u32 };
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[range] })?;
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[VkVertexInputBindingDescription {
                binding: 0,
                stride: size_of_val(&TRIANGLE[0]) as u32,
                input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
            }],
            vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0)],
            rendering_color_attachment_formats: &[FORMAT],
            rendering_depth_attachment_format: context.depth_format,
            ..Default::default()
        };
        let pipeline = Pipeline::new(context.device, &layout, &description)?;

        let mut vertices = Buffer::new(context.device, &BufferDescription::new(size_of_val(&TRIANGLE) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT), MemoryAccess::CpuWrite)?;
        vertices.map_and_write(&TRIANGLE)?;
        let color = create_color_image(context)?;
        Ok(Self { vulkan: load_vulkan(), instance, layout, pipeline, vertices, color, result })
    }
}

/// Assez grande pour toutes les tailles de fenêtre du test.
fn create_color_image(context: &RenderContext) -> Result<Image, VkError> {
    let usage = VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    Image::new(context.device, &ImageDescription { format: FORMAT, extent: VkExtent3D::from(VkExtent2D::new(128, 96)), usage, ..Default::default() }, MemoryAccess::Gpu)
}

impl Renderer for DepthRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let RenderFrame { commands, depth, size, .. } = frame;
        assert_eq!((depth.extent().width(), depth.extent().height()), (size.width(), size.height()), "la profondeur suit la taille de la fenêtre");

        commands.transition_image_layout(&self.color, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.transition_image_layout(*depth, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(size, Some(VkRenderingAttachmentInfo::depth(depth.image_view()?.handle())), &[VkRenderingAttachmentInfo::color(self.color.image_view()?.handle(), [0.0; 4])]);
        commands.set_viewport_and_scissor(size);
        commands.bind_graphic_pipeline(&self.pipeline);
        commands.bind_vertex_buffers(0, &[(&self.vertices, 0)]);
        // Le plus proche d'abord : sans la profondeur, le second le recouvrirait.
        for triangle in [NEAR_RED, FAR_GREEN] {
            commands.push_constants(&self.layout, VERTEX, 0, &triangle);
            commands.draw(3, 1, 0, 0);
        }
        commands.end_rendering();

        commands.transition_image_layout(&self.color, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::from(*size),
            ..Default::default()
        };
        copy_image_to_buffer(&self.vulkan, &self.instance, &commands.handle(), self.color.handle(), self.result.handle(), &region);
        // La frame suivante écrit au même endroit, et le CPU relit à la fin : tous deux attendent cette copie.
        let copied = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
        let next = (copied.0 | VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, copied.1 | VkAccessFlags::VK_ACCESS_HOST_READ_BIT);
        commands.buffer_barrier(&self.result, copied, next);
        Ok(())
    }
}

/// Dessine une frame par taille, et renvoie le pixel au centre de la dernière.
fn draw(sizes: &[(u32, u32)]) -> Result<Option<[u8; 4]>, CoreError> {
    let Some(context) = create_context()? else { return Ok(None) };
    let instance = context.instance().raw().handle();
    let mut result = Buffer::new(context.device(), &BufferDescription::new(MAX_SIZE, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
    result.map()?;
    let result = Rc::new(result);
    let destination = result.clone();

    let description = PresenterDescription { width: sizes[0].0, height: sizes[0].1, vsync: true, frames_in_flight: 2 };
    let mut presenter = Presenter::new(context, &description, Box::new(move |context| Ok(Box::new(DepthRenderer::new(context, instance, destination)?))))?;
    let mut previous = sizes[0];
    for &(width, height) in sizes {
        if (width, height) != previous {
            presenter.window_resized();
            previous = (width, height);
        }
        presenter.draw(width, height, &SceneView::default())?;
    }
    drop(presenter); // attend le GPU
    assert_no_validation_message();

    let (width, height) = previous;
    let center = (height / 2 * width + width / 2) as usize;
    Ok(Some(result.read()?.as_chunks::<4>().0[center]))
}

#[test]
fn the_nearest_hides_the_farthest() -> Result<(), CoreError> {
    // Plusieurs frames : chacune efface la profondeur laissée par la précédente.
    if let Some(center) = draw(&[(64, 48); 4])? {
        assert_eq!(center, [255, 0, 0, 255]);
    }
    Ok(())
}

#[test]
fn follows_the_size_of_the_window() -> Result<(), CoreError> {
    if let Some(center) = draw(&[(64, 48), (64, 48), (128, 96), (128, 96), (32, 32)])? {
        assert_eq!(center, [255, 0, 0, 255]);
    }
    Ok(())
}
