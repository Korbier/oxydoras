//! Le rendu : le moteur enchaîne les frames, le jeu décide de ce qu'il dessine.
//!
//! Le jeu fournit un [`Renderer`]. Le [`Presenter`] s'occupe du reste : demander une image de la fenêtre, envoyer les commandes au
//! GPU, présenter l'image et suivre les changements de taille. [`GpuMeshes`] range les meshes du jeu sur le GPU et dessine
//! les objets qui s'en servent ; [`GpuTextures`] et [`GpuMaterials`] rangent les textures et les matériaux.
//! [`SortedObjects`] donne l'ordre du dessin, objets transparents compris.
//! [`push_lighting`] envoie les lumières, et le shader calcule l'éclairage avec `lighting.glsl`.
//!
//! Pour dessiner en plusieurs passes, un `Renderer` se sert d'un [`RenderGraph`](graph::RenderGraph). Les passes fournies par le moteur sont dans
//! [`passes`].
//!
//! Ce que le jeu donne à dessiner est dans [`mesh`] et [`asset`], et les panneaux de débogage dans [`debug`].

pub mod asset;
pub mod debug;
mod frame;
mod gpu;
pub mod graph;
pub mod mesh;
pub mod passes;

pub use frame::{FrameArena, FrameSlice, Presenter, PresenterDescription};
pub use gpu::{GpuMaterials, GpuMeshes, GpuTextures, MeshRange, Skin, SortedObjects, Staging, push_lighting};

use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::image::Image;
use oxydoras_ext_vulkan::toolkit::swap_chain::swap_chain_image::SwapChainImage;
use oxydoras_ext_vulkan::toolkit::vk::{VkExtent2D, VkFormat};
use crate::error::GameError;
use crate::scene::SceneView;
use crate::application::stats::StatService;

/// Le format d'une image où la lumière peut dépasser 1. Tous les GPU savent dessiner dedans et la lire.
///
/// À donner à [`RenderGraph::create_image`](graph::RenderGraph::create_image). Elle ne s'affiche pas telle quelle : une passe
/// [`tone_mapping`](passes::FullScreenPass::tone_mapping) la ramène entre 0 et 1.
pub const HDR_FORMAT: VkFormat = VkFormat::VK_FORMAT_R16G16B16A16_SFLOAT;

/// Ce que le jeu dessine.
///
/// Ses objets Vulkan se créent avant lui, avec un [`RenderContext`], et se détruisent avec lui : pas de `setup` ni de `destroy`. Le
/// moteur attend que le GPU ait fini avant de le laisser partir.
///
/// Seulement à la fin, en revanche : un buffer ou une image remplacés en cours de jeu sont peut-être encore lus par les frames
/// précédentes. Les garder jusqu'à ce que `frames_in_flight` nouvelles frames soient passées.
pub trait Renderer {
    /// Enregistre les commandes d'une frame. Le command buffer est déjà ouvert, et le moteur le fermera.
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError>;
}

/// Crée le [`Renderer`], une fois la fenêtre ouverte et le GPU choisi.
pub type CreateRenderer = Box<dyn FnOnce(&RenderContext) -> Result<Box<dyn Renderer>, GameError>>;

/// De quoi créer les objets du rendu.
#[derive(Debug, Clone, Copy)]
pub struct RenderContext<'a> {
    pub device: &'a Device,

    /// Le format des images de la fenêtre, à donner aux pipelines qui dessinent dedans.
    pub format: VkFormat,

    /// Le format de [`RenderFrame::depth`], à donner aux pipelines qui s'en servent.
    pub depth_format: VkFormat,

    /// Ce que le CPU modifie à chaque frame, comme un descriptor set, doit exister en autant d'exemplaires : le GPU lit encore les
    /// précédents. Pour des données, [`FrameArena`] s'en occupe.
    pub frames_in_flight: usize,
}

/// La frame à dessiner.
#[derive(Debug, Clone, Copy)]
pub struct RenderFrame<'a> {
    /// Ce que les états du jeu montrent.
    pub view: &'a SceneView,

    pub commands: &'a CommandBuffer,

    /// L'image de la fenêtre. La passer en `COLOR_ATTACHMENT_OPTIMAL` avant de dessiner : son ancien contenu est perdu. Le moteur la
    /// prépare ensuite pour la présentation.
    pub image: &'a SwapChainImage,

    /// La profondeur de chaque pixel : ce qui est près cache ce qui est loin, quel que soit l'ordre des dessins. À la même taille que
    /// `image`, et facultative.
    ///
    /// La passer en `DEPTH_STENCIL_ATTACHMENT_OPTIMAL` à chaque frame, même si elle y est déjà : toutes les frames partagent cette image, et
    /// c'est ce qui les fait attendre leur tour. L'effacer aussi, ce que fait `VkRenderingAttachmentInfo::depth`.
    ///
    /// Elle est inversée : 1 tout près, 0 au plus loin. Voir [`Projection::clip_from_view`](crate::scene::Projection::clip_from_view).
    pub depth: &'a Image,

    /// La taille de l'image. Elle change avec la fenêtre.
    pub size: VkExtent2D,

    /// Où écrire ce que le GPU lira pendant cette frame seulement : caméra, position des objets...
    pub arena: FrameArena<'a>,

    /// Où écrire ce qui doit être copié dans la mémoire du GPU, et y rester.
    pub staging: Staging<'a>,

    /// Où ajouter des mesures de temps. Le render graph mesure déjà ses passes.
    pub stats: &'a StatService,

    /// Quel exemplaire utiliser, de 0 à `frames_in_flight - 1`. Le GPU a fini de s'en servir.
    pub index: usize,
}

impl RenderFrame<'_> {
    /// La largeur divisée par la hauteur, pour [`Camera::clip_from_world`](crate::scene::Camera::clip_from_world).
    pub fn aspect_ratio(&self) -> f32 {
        self.size.width() as f32 / self.size.height() as f32
    }
}
