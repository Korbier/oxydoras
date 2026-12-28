use std::sync::mpsc::Receiver;

use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::imgui::Condition;
use oxydoras_core::rendering::debug::Ui;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_ext_vulkan::toolkit::vk::VkFormat;

use crate::states::game::Hud;
use crate::rendering::scene_pass::ScenePass;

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
    pub fn new(context: &RenderContext, updates: AssetUpdates, hud: Receiver<Hud>) -> Result<Self, GameError> {
        let resources = Resources {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
        };

        let mut graph = RenderGraph::new(context);
        let (window, depth) = (graph.window(), graph.depth());

        let scene = graph.create_image("scène", VkFormat::VK_FORMAT_R8G8B8A8_SRGB);

        graph.set_background(scene, [0.01, 0.01, 0.03, 1.0]);
        graph.add_pass(ScenePass::new(context, &resources, scene, depth)?)?;
        graph.add_pass(FullScreenPass::outline(context, scene, window)?)?;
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

pub fn panels(hud: Receiver<Hud>) -> impl FnMut(&Ui, &SceneView) {
    let mut last = Hud::default();

    move |ui, _| {
        if let Some(hud) = hud.try_iter().last() {
            last = hud;
        }
        ui.window("Partie").position([20.0, 480.0], Condition::FirstUseEver).size([200.0, 90.0], Condition::FirstUseEver).build(|| {
            ui.text(format!("Score : {}", last.score));
            ui.text(format!("Vies : {}", last.lives));
            ui.text(format!(
                "Statut : {}",
                match last.status {
                    crate::states::game::Status::Lost => "You lost !",
                    crate::states::game::Status::Paused => "Game paused",
                    crate::states::game::Status::Playing => "Playing ...",
                    crate::states::game::Status::Won => "You won",
                }
            ));
        });
    }
}
