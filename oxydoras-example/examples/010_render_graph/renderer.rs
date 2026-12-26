use std::path::Path;

use oxydoras_core::asset::AssetUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::render::graph::RenderGraph;
use oxydoras_core::render::passes::FullScreenPass;
use oxydoras_core::render::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer};
use oxydoras_vulkan::toolkit::vk::VkFormat;

use crate::scene_pass::ScenePass;

const OUTLINE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/010_render_graph/shaders/outline.frag.spv");
const OLD_PHOTO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/010_render_graph/shaders/old_photo.frag.spv");

/// Ce que les passes se partagent. Ici, seule `ScenePass` s'en sert ; une passe d'ombres aurait besoin des mêmes meshes.
pub struct Resources {
    pub meshes: GpuMeshes,
    pub textures: GpuTextures,
    pub materials: GpuMaterials,
}

/// Il ne dessine plus rien lui-même : il décrit l'enchaînement des passes, une fois.
pub struct GraphRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl GraphRenderer {
    pub fn new(context: &RenderContext, updates: AssetUpdates) -> Result<Self, GameError> {
        let resources = Resources {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
        };

        let mut graph = RenderGraph::new(context);
        let (window, depth) = (graph.window(), graph.depth());
        let scene = graph.create_image("scène", VkFormat::VK_FORMAT_R8G8B8A8_SRGB);
        let drawing = graph.create_image("dessin", VkFormat::VK_FORMAT_R8G8B8A8_SRGB);
        graph.set_background(scene, [0.55, 0.7, 0.85, 1.0]);

        // scène ──▶ contours ──▶ vieille photo ──▶ fenêtre
        graph.add_pass(ScenePass::new(context, &resources, scene, depth)?)?;
        graph.add_pass(FullScreenPass::new(context, "contours", Path::new(OUTLINE), scene, drawing)?)?;
        graph.add_pass(FullScreenPass::new(context, "vieille photo", Path::new(OLD_PHOTO), drawing, window)?)?;
        Ok(Self { resources, graph })
    }
}

impl Renderer for GraphRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.resources.meshes.update(frame)?;
        self.resources.textures.update(frame)?;
        self.resources.materials.update(frame, &self.resources.textures)?;
        self.graph.execute(frame, &self.resources)
    }
}
