use std::sync::Arc;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use crate::common::error::CoreError;
use crate::common::resources::Resources;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use crate::engine::services::renderer_service::render_graph::render_graph_registry::RenderGraphRegistry;
use crate::engine::services::renderer_service::render_graph::resource_id::{ResourceId, RES_SWAPCHAIN};
use crate::engine::services::stat_service::stat_service::StatsService;
use crate::frame::frame_context::FrameContext;

/// Type d'accès d'une passe à une ressource image.
///
/// Détermine le `VkImageLayout` attendu par la passe, ce qui permet au graphe
/// de calculer les transitions nécessaires entre passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentAccess {
    /// L'image est écrite comme color attachment (→ `COLOR_ATTACHMENT_OPTIMAL`).
    ColorWrite,
    /// L'image est écrite comme depth/stencil (→ `DEPTH_STENCIL_ATTACHMENT_OPTIMAL`).
    DepthWrite,
    /// L'image est lue en lecture seule comme depth/stencil (→ `DEPTH_STENCIL_READ_ONLY_OPTIMAL`).
    DepthRead,
    /// L'image est lue dans un fragment shader (→ `SHADER_READ_ONLY_OPTIMAL`).
    ShaderRead,
    /// L'image est prête à être présentée à l'écran (→ `PRESENT_SRC_KHR`).
    Present,
}

impl AttachmentAccess {
    /// Retourne true si cet accès écrit dans la ressource (utile pour le tri topo).
    pub fn is_write(self) -> bool {
        matches!(self, AttachmentAccess::ColorWrite | AttachmentAccess::DepthWrite)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PassResource {
    pub id: ResourceId,
    pub is_depth: bool,
    pub format: VkFormat,
}

impl PassResource {

    pub fn color(id: ResourceId, format: VkFormat) -> Self {
        Self { id, format, is_depth: false }
    }

    pub fn depth(id: ResourceId, format: VkFormat) -> Self {
        Self { id, format, is_depth: true }
    }

    pub fn is_swapchain(&self) -> bool {
        self.id == RES_SWAPCHAIN
    }

}

// ── PassAttachment ────────────────────────────────────────────────────────────

/// Décrit l'accès d'une passe à une ressource déclarée dans le [`ResourceRegistry`].
pub struct PassAttachment {
    /// Identifiant symbolique de la ressource (ex : `RES_GEOMETRY_COLOR`).
    pub resource: ResourceId,
    /// Nature de l'accès : écriture couleur, lecture shader, etc.
    pub access: AttachmentAccess,
}

/// Regroupe toutes les dépendances "globales" dont une passe peut avoir besoin
/// pour s'exécuter (bind de descriptor sets, résolution de ressources GPU, lecture
/// des vues de scène...). Évite de faire grossir la signature de `execute`/`PassExecuteFn`
/// à chaque fois qu'une passe a besoin d'un nouveau service : on ajoute un champ ici,
/// pas un paramètre partout.
pub struct PassContext<'a> {
    pub vk_context: Arc<VulkanContext>,
    pub render_graph_registry: &'a RenderGraphRegistry,
    pub command_buffer: &'a ManagedCommandBuffer,
    pub gpu_resource_manager: &'a mut GpuResourceManager,
    pub asset_service: &'a AssetService,
    pub stats_service: Arc<StatsService>,
    pub frame_context: &'a mut FrameContext,
    pub frame_index: usize,
    pub image_index: usize,
    pub renderer_resource: &'a mut Resources,
}

// ── Pass ──────────────────────────────────────────────────────────────────────

/// Une passe de rendu complète : possède son pipeline/pipeline_layout/toute
/// ressource GPU qui lui est propre, et sait s'exécuter dans le graphe.
///
/// Contrairement à un simple couple `reads`/`writes` + closure, une passe est
/// ici un objet à part entière : elle porte son propre cycle de vie
/// (`destroy`/`resize`), ce qui évite d'avoir à capturer ses ressources dans
/// une closure ou à les faire vivre ailleurs (ex : dans le renderer maître).
pub trait Pass {

    /// Nom unique de la passe (debug, tri topologique).
    fn name(&self) -> &'static str;

    /// Ressources lues par cette passe (dépendances implicites vers les passes
    /// qui les écrivent). Par défaut : aucune lecture.
    fn reads(&self) -> &[PassAttachment] {
        &[]
    }

    /// Ressources écrites par cette passe.
    fn writes(&self) -> &[PassAttachment];

    /// # Invariant
    /// Les transitions de layout sont injectées *avant* l'appel par le graphe
    /// compilé : la passe suppose donc que ses ressources sont déjà dans le
    /// bon layout à son entrée.
    fn execute(&mut self, ctx: &mut PassContext) -> Result<(), CoreError>;

    /// Libère les ressources Vulkan propres à la passe (pipeline, images...).
    /// No-op par défaut pour les passes qui n'en possèdent pas.
    fn destroy(&mut self, _vk_context: Arc<VulkanContext>) {}

    /// Réagit au resize après la recréation des ressources transitoires du
    /// graphe ; une passe peut notamment y relier ses descripteurs aux nouvelles
    /// vues d'image. No-op par défaut.
    fn resize(
        &mut self,
        _vk_context: Arc<VulkanContext>,
        _render_graph_registry: &RenderGraphRegistry,
        _new_extent: &VkExtent2D,
    ) -> Result<(), CoreError> {
        Ok(())
    }

}
