use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer};

use crate::scene_pass::ScenePass;

/// Ce que les passes se partagent.
pub struct Resources {
    pub meshes: GpuMeshes,
    pub textures: GpuTextures,
    pub materials: GpuMaterials,
}

/// L'enchaînement des passes. Une seule pour l'instant ; un effet ou une interface s'ajoutera à la suite, avec `add_pass`.
pub struct GameRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl GameRenderer {
    pub fn new(context: &RenderContext, updates: AssetUpdates) -> Result<Self, GameError> {
        let resources = Resources {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
        };

        let mut graph = RenderGraph::new(context);
        let (window, depth) = (graph.window(), graph.depth());
        graph.set_background(window, [0.01, 0.01, 0.03, 1.0]);
        graph.add_pass(ScenePass::new(context, &resources, window, depth)?)?;
        Ok(Self { resources, graph })
    }
}

impl Renderer for GameRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.resources.meshes.update(frame)?;
        self.resources.textures.update(frame)?;
        self.resources.materials.update(frame, &self.resources.textures)?;
        self.graph.execute(frame, &self.resources)
    }
}
