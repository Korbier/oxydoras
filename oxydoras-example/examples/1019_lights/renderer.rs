use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::CommandSender;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, HDR_FORMAT, RenderContext, RenderFrame, Renderer};

use crate::light_pass::LightPass;
use crate::panels::{WorkshopCommand, panels};

/// Ce que les passes se partagent.
pub struct Resources {
    pub meshes: GpuMeshes,
    pub textures: GpuTextures,
    pub materials: GpuMaterials,
}

pub struct LightRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl LightRenderer {
    pub fn new(context: &RenderContext, updates: AssetUpdates, commands: CommandSender<WorkshopCommand>) -> Result<Self, GameError> {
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
        graph.add_pass(LightPass::new(context, &resources, scene, depth)?)?;
        graph.add_pass(FullScreenPass::tone_mapping(context, scene, window)?)?;
        // En dernier : elle dessine par-dessus, avec les couleurs de l'écran.
        graph.add_pass(GuiPass::new(context, window, panels(commands))?)?;
        Ok(Self { resources, graph })
    }
}

impl Renderer for LightRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.resources.meshes.update(frame)?;
        self.resources.textures.update(frame)?;
        self.resources.materials.update(frame, &self.resources.textures)?;
        self.graph.execute(frame, &self.resources)
    }
}
