use oxydoras_core::error::GameError;
use oxydoras_core::rendering::asset::{AssetUpdates, LoadingReport};
use oxydoras_core::rendering::debug::{ValueReader, loading_window};
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, HDR_FORMAT, RenderContext, RenderFrame, Renderer};

use crate::scene_pass::ScenePass;

/// Ce que les passes se partagent.
pub struct Resources {
    pub meshes: GpuMeshes,
    pub textures: GpuTextures,
    pub materials: GpuMaterials,
}

pub struct StreamingRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl StreamingRenderer {
    pub fn new(context: &RenderContext, updates: AssetUpdates, mut loading: ValueReader<LoadingReport>) -> Result<Self, GameError> {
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
        graph.add_pass(ScenePass::new(context, &resources, scene, depth)?)?;
        graph.add_pass(FullScreenPass::tone_mapping(context, scene, window)?)?;
        graph.add_pass(GuiPass::new(context, window, move |ui, _view| loading_window(ui, loading.latest()))?)?;
        Ok(Self { resources, graph })
    }
}

impl Renderer for StreamingRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        // Chacun envoie ce que le budget de la frame permet, et reprend à la suivante. Il n'y a rien d'autre à faire ici.
        self.resources.meshes.update(frame)?;
        self.resources.textures.update(frame)?;
        self.resources.materials.update(frame, &self.resources.textures)?;
        self.graph.execute(frame, &self.resources)
    }
}
