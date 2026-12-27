pub mod pipeline_layout;
pub mod shader_module;

use std::path::Path;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkCompareOp, VkDynamicState, VkFormat};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkCullModeFlags, VkShaderStageFlags};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use crate::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::toolkit::pipeline::pipeline_layout::PipelineLayout;
use crate::toolkit::pipeline::shader_module::ShaderModule;
use crate::wrappers::{RawPipeline, RawPipelineDescription, RawShaderModule};

#[derive(Debug, Clone, Copy)]
pub struct PipelineDescription<'a> {
    /// La taille du viewport et du scissor. Elle ne sert que s'ils ne sont pas dans `dynamic_states`.
    pub extent: VkExtent2D,

    /// Le chemin de chaque fichier SPIR-V, et l'étape à laquelle il sert.
    pub shaders: &'a [(&'a Path, VkShaderStageFlags)],

    /// Des shaders de plus, déjà en mémoire : le contenu d'un fichier SPIR-V, par exemple inclus dans le programme avec `include_bytes!`.
    pub embedded_shaders: &'a [(&'a [u8], VkShaderStageFlags)],

    pub vertex_input_binding_description: &'a [VkVertexInputBindingDescription],
    pub vertex_input_attribute_description: &'a [VkVertexInputAttributeDescription],

    /// Vide, les couleurs remplacent celles d'avant, sans transparence. Sinon, un élément par format de
    /// `rendering_color_attachment_formats`, dans le même ordre.
    pub color_blend_attachment_states: &'a [VkPipelineColorBlendAttachmentState],

    /// Ce que le command buffer donnera avant de dessiner. Par défaut le viewport et le scissor, avec
    /// `CommandBuffer::set_viewport_and_scissor` : le pipeline survit alors à un changement de taille de la fenêtre.
    pub dynamic_states: &'a [VkDynamicState],

    /// Les formats des images données à `CommandBuffer::begin_rendering`.
    pub rendering_color_attachment_formats: &'a [VkFormat],
    /// Active le test de profondeur, sauf avec `VK_FORMAT_UNDEFINED` : le plus proche l'emporte. La profondeur est
    /// **inversée** : 1 tout près, 0 au plus loin. `VkRenderingAttachmentInfo::depth` efface donc à 0.
    pub rendering_depth_attachment_format: VkFormat,

    /// À `false`, le pipeline respecte la profondeur sans la changer, par exemple pour des objets transparents.
    pub depth_write_enable: bool,

    /// Les faces à ne pas dessiner. La face avant est celle dont les sommets tournent, à l'écran, dans le sens inverse des
    /// aiguilles d'une montre.
    pub cull_mode: VkCullModeFlags,
}

impl Default for PipelineDescription<'_> {
    fn default() -> Self {
        PipelineDescription {
            extent: VkExtent2D::default(),
            shaders: &[],
            embedded_shaders: &[],
            vertex_input_binding_description: &[],
            vertex_input_attribute_description: &[],
            color_blend_attachment_states: &[],
            dynamic_states: &[VkDynamicState::VK_DYNAMIC_STATE_VIEWPORT, VkDynamicState::VK_DYNAMIC_STATE_SCISSOR],
            rendering_color_attachment_formats: &[],
            rendering_depth_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            depth_write_enable: true,
            cull_mode: VkCullModeFlags::VK_CULL_MODE_BACK_BIT,
        }
    }
}

/// Un pipeline graphique, pour dessiner entre `CommandBuffer::begin_rendering` et `end_rendering`.
#[derive(Debug)]
pub struct Pipeline {
    raw_pipeline: RawPipeline,
}

impl Pipeline {
    /// Lit et compile les shaders : à faire au chargement, pas pendant une frame.
    ///
    /// Renvoie `VkError::PipelineBlendStatesMismatch` si `color_blend_attachment_states` n'a pas la bonne taille.
    pub fn new(device: &Device, layout: &PipelineLayout, description: &PipelineDescription) -> Result<Self, VkError> {
        // Vulkan veut exactement un état par image de couleur.
        let format_count = description.rendering_color_attachment_formats.len();
        let blend_state_count = description.color_blend_attachment_states.len();
        if blend_state_count != 0 && blend_state_count != format_count {
            return Err(VkError::PipelineBlendStatesMismatch { format_count, blend_state_count });
        }
        let opaque: Vec<_> = (0..format_count).map(|_| VkPipelineColorBlendAttachmentState::default()).collect();
        let color_blend_attachment_states = if blend_state_count == 0 { &opaque } else { description.color_blend_attachment_states };

        // Vulkan n'a plus besoin des shaders une fois le pipeline créé : `Drop` les détruit au retour.
        let mut shader_modules = description.shaders.iter().map(|(source_path, stage)| ShaderModule::new(device, *stage, source_path)).collect::<Result<Vec<_>, _>>()?;
        for (source, stage) in description.embedded_shaders {
            shader_modules.push(ShaderModule::from_bytes(device, *stage, source)?);
        }
        let raw_shader_modules: Vec<_> = shader_modules.iter().map(|shader_module| shader_module.raw()).collect();

        let raw_description = Pipeline::create_raw_description(description, &raw_shader_modules, color_blend_attachment_states);
        let raw_pipeline = RawPipeline::new(device.raw(), layout.raw(), &raw_description)?;

        Ok(Self { raw_pipeline })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_pipeline.handle()
    }

    pub fn raw(&self) -> &RawPipeline {
        &self.raw_pipeline
    }
}

impl Pipeline {
    fn create_raw_description<'a>(description: &PipelineDescription<'a>, shader_modules: &'a [&'a RawShaderModule], color_blend_attachment_states: &'a [VkPipelineColorBlendAttachmentState]) -> RawPipelineDescription<'a> {
        let use_depth = description.rendering_depth_attachment_format != VkFormat::VK_FORMAT_UNDEFINED;

        RawPipelineDescription {
            extent: description.extent,
            shader_modules,
            vertex_input_binding_description: description.vertex_input_binding_description,
            vertex_input_attribute_description: description.vertex_input_attribute_description,
            color_blend_attachment_states,
            dynamic_states: description.dynamic_states,
            rendering_color_attachment_formats: description.rendering_color_attachment_formats,
            rendering_depth_attachment_format: description.rendering_depth_attachment_format,
            // Pas de stencil : `CommandBuffer::begin_rendering` ne reçoit pas d'image pour lui.
            rendering_stencil_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            depth_test_enable: use_depth,
            depth_write_enable: use_depth && description.depth_write_enable,
            // Un `f32` est bien plus précis près de 0, et la perspective tasse justement là ce qui est loin.
            depth_compare_op: VkCompareOp::VK_COMPARE_OP_GREATER,
            rasterization_culling: description.cull_mode,
        }
    }
}
