use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::{CommandSender, ValueReader};
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, HDR_FORMAT, RenderContext, RenderFrame, Renderer};

use crate::lit_scene_pass::{Lamp, LitScenePass};
use crate::panels::{BallCommand, BallStatus, panels};

/// Ce que les passes se partagent.
pub struct Resources {
    pub meshes: GpuMeshes,
    /// Aucun objet n'a de texture ici, mais `GpuMaterials` en a besoin pour ranger les matériaux.
    pub textures: GpuTextures,
    pub materials: GpuMaterials,
}

pub struct BallRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl BallRenderer {
    pub fn new(context: &RenderContext, updates: AssetUpdates, lamps: Vec<Lamp>, status: ValueReader<BallStatus>, commands: CommandSender<BallCommand>) -> Result<Self, GameError> {
        let resources = Resources {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
        };

        let mut graph = RenderGraph::new(context);
        let (window, depth) = (graph.window(), graph.depth());
        let scene = graph.create_image("scène", HDR_FORMAT);
        graph.set_background(scene, [0.004, 0.006, 0.012, 1.0]);

        // scène en HDR ──▶ tone mapping ──▶ interface ──▶ fenêtre
        graph.add_pass(LitScenePass::new(context, scene, depth, lamps)?)?;
        graph.add_pass(FullScreenPass::tone_mapping(context, scene, window)?)?;
        // En dernier : elle dessine par-dessus, avec les couleurs de l'écran.
        graph.add_pass(GuiPass::new(context, window, panels(status, commands))?)?;
        Ok(Self { resources, graph })
    }
}

impl Renderer for BallRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.resources.meshes.update(frame)?;
        self.resources.textures.update(frame)?;
        self.resources.materials.update(frame, &self.resources.textures)?;
        self.graph.execute(frame, &self.resources)
    }
}
