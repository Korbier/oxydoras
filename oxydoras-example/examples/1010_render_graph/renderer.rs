use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::StatsPanel;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer};
use oxydoras_ext_vulkan::toolkit::vk::VkFormat;

use crate::scene_pass::ScenePass;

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

        // scène ──▶ contours ──▶ vieille photo ──▶ interface ──▶ fenêtre
        graph.add_pass(ScenePass::new(context, &resources, scene, depth)?)?;
        graph.add_pass(FullScreenPass::outline(context, scene, drawing)?)?;
        graph.add_pass(FullScreenPass::old_photo(context, drawing, window)?)?;
        // La fenêtre des mesures de temps, que F1 ouvre et ferme.
        let mut stats = StatsPanel::default();
        graph.add_pass(GuiPass::new(context, window, move |ui, view| stats.show(ui, view))?)?;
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
