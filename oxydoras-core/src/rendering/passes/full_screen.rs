use std::fmt::{Debug, Formatter};
use std::path::Path;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::DescriptorResource;
use oxydoras_ext_vulkan::toolkit::image::sampler::{Sampler, SamplerDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorPoolSize, VkDescriptorSetLayoutBinding, VkDescriptorType, VkFilter, VkPushConstantRange, VkSamplerAddressMode, VkShaderStageFlags};
use crate::error::GameError;
use crate::rendering::{RenderContext, RenderFrame};
use crate::rendering::graph::{GraphImage, Pass, PassFrame};

/// Un effet sur toute l'image : lit une image, parfois plusieurs, et calcule chaque pixel d'une autre avec un fragment shader.
///
/// Certains sont déjà écrits, comme [`tone_mapping`](Self::tone_mapping) et [`outline`](Self::outline). Pour les autres, le jeu donne son shader à
/// [`new`](Self::new). Il reçoit l'image et la place du pixel, (0, 0) en haut à gauche et (1, 1) en bas à droite :
///
/// ```glsl
/// #version 450
///
/// layout(set = 0, binding = 0) uniform sampler2D source;
///
/// layout(location = 0) in vec2 place;
///
/// layout(location = 0) out vec4 pixel;
///
/// void main() {
///     // Un négatif.
///     pixel = vec4(1.0 - texture(source, place).rgb, 1.0);
/// }
/// ```
///
/// Pour en enchaîner plusieurs, une image entre chaque : une passe ne peut pas lire l'image qu'elle écrit.
pub struct FullScreenPass {
    name: String,
    /// Ce que le shader lit, dans l'ordre de ses bindings, chacune avec son sampler. La première est l'image à transformer.
    sources: Vec<(GraphImage, Sampler)>,
    target: GraphImage,
    /// Un par frame en vol : l'image lue change avec la fenêtre.
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    /// Ce que le shader reçoit à chaque frame, s'il en a besoin.
    read_settings: Option<ReadSettings>,
}

/// Jusqu'à 16 nombres de 32 bits, entiers ou flottants, dans un bloc `push_constant`. De quoi y mettre une matrice. Un shader peut n'en lire que
/// les premiers.
pub(super) type Settings = [u32; 16];

/// Calcule les réglages d'une frame. Elle peut garder quelque chose d'une frame à l'autre, comme le temps écoulé.
pub(super) type ReadSettings = Box<dyn FnMut(&RenderFrame) -> Settings>;

/// Un triangle deux fois plus grand que l'écran. Inclus dans le programme : le jeu n'a pas à fournir ce fichier.
pub(super) const VERTEX_SHADER: &[u8] = include_bytes!("shaders/full_screen.vert.spv");

pub(super) const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
pub(super) const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;

impl FullScreenPass {
    /// Un effet du jeu. `shader` : le chemin du fragment shader, en SPIR-V. `source` est l'image à lire, et `target` celle à écrire.
    pub fn new(context: &RenderContext, name: impl Into<String>, shader: &Path, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        let shaders = PipelineDescription { shaders: &[(shader, FRAGMENT)], embedded_shaders: &[(VERTEX_SHADER, VERTEX)], ..Default::default() };
        Self::with_shaders(context, name.into(), &shaders, &[source], None, target)
    }

    /// Un effet du moteur, dont le shader est inclus dans le programme. `sources` : les images à lire, dans l'ordre des bindings du shader. Coupé,
    /// l'effet recopie la première couleur de la liste.
    pub(super) fn embedded(context: &RenderContext, name: &str, shader: &[u8], sources: &[GraphImage], target: GraphImage) -> Result<Self, VkError> {
        let shaders = PipelineDescription { embedded_shaders: &[(VERTEX_SHADER, VERTEX), (shader, FRAGMENT)], ..Default::default() };
        Self::with_shaders(context, name.to_string(), &shaders, sources, None, target)
    }

    /// La même chose, pour un shader qui a un bloc `push_constant`.
    pub(super) fn with_settings(context: &RenderContext, name: &str, shader: &[u8], sources: &[GraphImage], target: GraphImage, read_settings: impl FnMut(&RenderFrame) -> Settings + 'static) -> Result<Self, VkError> {
        let shaders = PipelineDescription { embedded_shaders: &[(VERTEX_SHADER, VERTEX), (shader, FRAGMENT)], ..Default::default() };
        Self::with_shaders(context, name.to_string(), &shaders, sources, Some(Box::new(read_settings)), target)
    }

    fn with_shaders(context: &RenderContext, name: String, shaders: &PipelineDescription, sources: &[GraphImage], read_settings: Option<ReadSettings>, target: GraphImage) -> Result<Self, VkError> {
        let device = context.device;
        let descriptor_type = VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
        let bindings: Vec<_> = (0..sources.len() as u32).map(|binding| VkDescriptorSetLayoutBinding::new(binding, descriptor_type, FRAGMENT)).collect();
        let set_layout = DescriptorSetLayout::new(device, &bindings)?;
        let set_count = context.frames_in_flight as u32;
        let pool_sizes = [VkDescriptorPoolSize { descriptor_type, descriptor_count: set_count * sources.len() as u32 }];
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription { max_sets: set_count, pool_sizes: &pool_sizes, update_after_bind: false })?;
        let settings = VkPushConstantRange { stage_flags: FRAGMENT, offset: 0, size: size_of::<Settings>() as u32 };
        let push_constant_ranges: &[_] = if read_settings.is_some() { &[settings] } else { &[] };
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout], push_constant_ranges })?;
        let description = PipelineDescription { rendering_color_attachment_formats: &[target.format()], ..*shaders };

        Ok(Self {
            name,
            sources: sources.iter().map(|&source| Ok((source, create_sampler(context, source)?))).collect::<Result<_, VkError>>()?,
            target,
            frame_sets: (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?,
            pipeline: Pipeline::new(device, &layout, &description)?,
            layout,
            read_settings,
        })
    }
}

fn create_sampler(context: &RenderContext, source: GraphImage) -> Result<Sampler, VkError> {
    // Un GPU n'est pas obligé de savoir mélanger deux profondeurs.
    let filter = if source.is_depth() { VkFilter::VK_FILTER_NEAREST } else { VkFilter::VK_FILTER_LINEAR };
    // Lire un peu hors de l'image donne son bord, pas le côté opposé.
    let address_mode = VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    let description = SamplerDescription {
        mag_filter: filter,
        min_filter: filter,
        address_mode_u: address_mode,
        address_mode_v: address_mode,
        ..Default::default()
    };
    Sampler::new(context.device, &description)
}

impl Debug for FullScreenPass {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FullScreenPass").field("name", &self.name).field("sources", &self.sources).field("target", &self.target).finish_non_exhaustive()
    }
}

impl<S> Pass<S> for FullScreenPass {
    fn name(&self) -> &str {
        &self.name
    }

    fn reads(&self) -> Vec<GraphImage> {
        self.sources.iter().map(|(image, _)| *image).collect()
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.target]
    }

    fn record(&mut self, pass: &PassFrame, _shared: &S) -> Result<(), GameError> {
        let commands = pass.frame.commands;
        let frame_set = &self.frame_sets[pass.frame.index];
        for (binding, (source, sampler)) in self.sources.iter().enumerate() {
            frame_set.link(binding as u32, &DescriptorResource::texture(pass.image(*source), sampler)?)?;
        }
        commands.bind_graphic_pipeline(&self.pipeline);
        commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set], &[]);
        if let Some(read_settings) = &mut self.read_settings {
            commands.push_constants(&self.layout, FRAGMENT, 0, &read_settings(pass.frame));
        }
        commands.draw(3, 1, 0, 0);
        Ok(())
    }
}
