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
use crate::rendering::RenderContext;
use crate::rendering::graph::{GraphImage, Pass, PassFrame};
use crate::scene::SceneView;

/// Un effet sur toute l'image : lit une image, et calcule chaque pixel d'une autre avec un fragment shader.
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
#[derive(Debug)]
pub struct FullScreenPass {
    name: String,
    source: GraphImage,
    target: GraphImage,
    sampler: Sampler,
    /// Un par frame en vol : l'image lue change avec la fenêtre.
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    /// Pour un effet que le jeu règle : ce que son shader reçoit à chaque frame.
    read_settings: Option<fn(&SceneView) -> Settings>,
}

/// Deux nombres de 32 bits, entiers ou flottants, dans un bloc `push_constant`.
pub(super) type Settings = [u32; 2];

/// Un triangle deux fois plus grand que l'écran. Inclus dans le programme : le jeu n'a pas à fournir ce fichier.
pub(super) const VERTEX_SHADER: &[u8] = include_bytes!("shaders/full_screen.vert.spv");

pub(super) const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
pub(super) const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;

impl FullScreenPass {
    /// Un effet du jeu. `shader` : le chemin du fragment shader, en SPIR-V. `source` est l'image à lire, et `target` celle à écrire.
    pub fn new(context: &RenderContext, name: impl Into<String>, shader: &Path, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        let shaders = PipelineDescription { shaders: &[(shader, FRAGMENT)], embedded_shaders: &[(VERTEX_SHADER, VERTEX)], ..Default::default() };
        Self::with_shaders(context, name.into(), &shaders, None, source, target)
    }

    /// Un effet du moteur, dont le shader est inclus dans le programme.
    pub(super) fn embedded(context: &RenderContext, name: &str, shader: &[u8], source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        let shaders = PipelineDescription { embedded_shaders: &[(VERTEX_SHADER, VERTEX), (shader, FRAGMENT)], ..Default::default() };
        Self::with_shaders(context, name.to_string(), &shaders, None, source, target)
    }

    pub(super) fn with_shaders(context: &RenderContext, name: String, shaders: &PipelineDescription, read_settings: Option<fn(&SceneView) -> Settings>, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        let device = context.device;
        let descriptor_type = VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
        let set_layout = DescriptorSetLayout::new(device, &[VkDescriptorSetLayoutBinding::new(0, descriptor_type, FRAGMENT)])?;
        let set_count = context.frames_in_flight as u32;
        let pool_sizes = [VkDescriptorPoolSize { descriptor_type, descriptor_count: set_count }];
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription { max_sets: set_count, pool_sizes: &pool_sizes, update_after_bind: false })?;
        let settings = VkPushConstantRange { stage_flags: FRAGMENT, offset: 0, size: size_of::<Settings>() as u32 };
        let push_constant_ranges: &[_] = if read_settings.is_some() { &[settings] } else { &[] };
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout], push_constant_ranges })?;
        let description = PipelineDescription { rendering_color_attachment_formats: &[target.format()], ..*shaders };

        // Un GPU n'est pas obligé de savoir mélanger deux profondeurs.
        let filter = if source.is_depth() { VkFilter::VK_FILTER_NEAREST } else { VkFilter::VK_FILTER_LINEAR };
        // Lire un peu hors de l'image donne son bord, pas le côté opposé.
        let address_mode = VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
        let sampler = SamplerDescription {
            mag_filter: filter,
            min_filter: filter,
            address_mode_u: address_mode,
            address_mode_v: address_mode,
            ..Default::default()
        };

        Ok(Self {
            name,
            source,
            target,
            sampler: Sampler::new(device, &sampler)?,
            frame_sets: (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?,
            pipeline: Pipeline::new(device, &layout, &description)?,
            layout,
            read_settings,
        })
    }
}

impl<S> Pass<S> for FullScreenPass {
    fn name(&self) -> &str {
        &self.name
    }

    fn reads(&self) -> Vec<GraphImage> {
        vec![self.source]
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.target]
    }

    fn record(&mut self, pass: &PassFrame, _shared: &S) -> Result<(), GameError> {
        let commands = pass.frame.commands;
        let frame_set = &self.frame_sets[pass.frame.index];
        frame_set.link(0, &DescriptorResource::texture(pass.image(self.source), &self.sampler)?)?;
        commands.bind_graphic_pipeline(&self.pipeline);
        commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set], &[]);
        if let Some(read_settings) = self.read_settings {
            commands.push_constants(&self.layout, FRAGMENT, 0, &read_settings(pass.frame.view));
        }
        commands.draw(3, 1, 0, 0);
        Ok(())
    }
}
