use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::StatsPanel;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, HDR_FORMAT, RenderContext, RenderFrame, Renderer};

use crate::lit_scene_pass::{Lamp, LitScenePass};

/// Ce que les passes se partagent.
pub struct Resources {
    pub meshes: GpuMeshes,
    /// Aucun objet n'a de texture ici, mais `GpuMaterials` en a besoin pour ranger les matériaux.
    pub textures: GpuTextures,
    pub materials: GpuMaterials,
}

pub struct HdrRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl HdrRenderer {
    pub fn new(context: &RenderContext, updates: AssetUpdates, lamps: Vec<Lamp>) -> Result<Self, GameError> {
        let resources = Resources {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
        };

        let mut graph = RenderGraph::new(context);
        let (window, depth) = (graph.window(), graph.depth());
        // Avec un format ordinaire, comme `VK_FORMAT_R8G8B8A8_SRGB`, la lumière serait coupée à 1 dès cette image.
        let scene = graph.create_image("scène", HDR_FORMAT);
        graph.set_background(scene, [0.004, 0.006, 0.012, 1.0]);

        // scène en HDR ──▶ tone mapping ──▶ interface ──▶ fenêtre
        graph.add_pass(LitScenePass::new(context, scene, depth, lamps)?)?;
        graph.add_pass(FullScreenPass::tone_mapping(context, scene, window)?)?;
        // La fenêtre des mesures de temps, que F1 ouvre et ferme.
        let mut stats = StatsPanel::default();
        graph.add_pass(GuiPass::new(context, window, move |ui, view| stats.show(ui, view))?)?;
        Ok(Self { resources, graph })
    }
}

impl Renderer for HdrRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.resources.meshes.update(frame)?;
        self.resources.textures.update(frame)?;
        self.resources.materials.update(frame, &self.resources.textures)?;
        self.graph.execute(frame, &self.resources)
    }
}
