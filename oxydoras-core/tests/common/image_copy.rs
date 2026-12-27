//! Relire une image d'un render graph : la dessiner dans la `Picture` du test.

use std::path::Path;

use oxydoras_core::error::GameError;
use oxydoras_core::rendering::{RenderContext, RenderFrame};
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::DescriptorResource;
use oxydoras_ext_vulkan::toolkit::image::Image;
use oxydoras_ext_vulkan::toolkit::image::sampler::{Sampler, SamplerDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkShaderStageFlags};

use crate::picture::{FORMAT, Picture};

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const FULL_SCREEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/rendering/passes/shaders/full_screen.vert.spv");

pub struct ImageCopy {
    picture: Picture,
    sampler: Sampler,
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    pipeline: Pipeline,
}

impl ImageCopy {
    /// `shader` : le chemin du fragment shader qui lit l'image.
    pub fn new(context: &RenderContext, picture: Picture, shader: &str) -> Result<Self, GameError> {
        let set_layout = DescriptorSetLayout::new(context.device, &[VkDescriptorSetLayoutBinding::new(0, VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, FRAGMENT)])?;
        let pool = DescriptorPool::new(context.device, &DescriptorPoolDescription::default())?;
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[&set_layout], push_constant_ranges: &[] })?;
        let description = PipelineDescription {
            shaders: &[(Path::new(FULL_SCREEN), VERTEX), (Path::new(shader), FRAGMENT)],
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        Ok(Self {
            picture,
            sampler: Sampler::new(context.device, &SamplerDescription::default())?,
            frame_sets: (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?,
            pipeline: Pipeline::new(context.device, &layout, &description)?,
            layout,
        })
    }

    /// `image` est une image qu'une passe du graphe vient de lire.
    pub fn draw(&self, frame: &RenderFrame, image: &Image) -> Result<(), GameError> {
        let frame_set = &self.frame_sets[frame.index];
        frame_set.link(0, &DescriptorResource::texture(image, &self.sampler)?)?;
        self.picture.begin(frame)?;
        frame.commands.bind_graphic_pipeline(&self.pipeline);
        frame.commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set], &[]);
        frame.commands.draw(3, 1, 0, 0);
        self.picture.end(frame);
        Ok(())
    }
}
