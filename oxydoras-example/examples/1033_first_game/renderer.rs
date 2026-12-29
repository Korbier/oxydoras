use oxydoras_core::error::GameError;
use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::rendering::debug::{StatsPanel, Ui, ValueReader};
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, HDR_FORMAT, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;

use crate::game::Hud;
use crate::scene_pass::ScenePass;

/// Ce que les passes se partagent.
pub struct Resources {
    pub meshes: GpuMeshes,
    pub textures: GpuTextures,
    pub materials: GpuMaterials,
}

pub struct GameRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl GameRenderer {
    pub fn new(context: &RenderContext, updates: AssetUpdates, hud: ValueReader<Hud>) -> Result<Self, GameError> {
        let resources = Resources {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
        };

        let mut graph = RenderGraph::new(context);
        let (window, depth) = (graph.window(), graph.depth());
        let scene = graph.create_image("scène", HDR_FORMAT);
        graph.set_background(scene, [0.02, 0.03, 0.06, 1.0]);

        // scène en HDR ──▶ tone mapping ──▶ interface ──▶ fenêtre
        graph.add_pass(ScenePass::new(context, &resources, scene, depth)?)?;
        graph.add_pass(FullScreenPass::tone_mapping(context, scene, window)?)?;
        graph.add_pass(GuiPass::new(context, window, panels(hud))?)?;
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

/// Le score, et la fenêtre des mesures de temps que F1 ouvre.
fn panels(mut hud: ValueReader<Hud>) -> impl FnMut(&Ui, &SceneView) {
    let mut stats = StatsPanel::default();
    move |ui, view| {
        stats.show(ui, view);
        let hud = hud.latest();
        ui.window("Partie").build(|| {
            ui.text(format!("Boules : {} / {}", hud.collected, hud.total));
            // 0 / 0 : le jeu n'a encore rien envoyé.
            if hud.total > 0 && hud.collected == hud.total {
                ui.text("Bravo ! Entrée pour rejouer.");
            }
        });
    }
}
