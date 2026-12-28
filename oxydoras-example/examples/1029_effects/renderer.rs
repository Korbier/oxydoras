use oxydoras_core::error::GameError;
use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::rendering::debug::CommandSender;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, HDR_FORMAT, RenderContext, RenderFrame, Renderer};
use oxydoras_ext_vulkan::toolkit::vk::VkFormat;

use crate::effects::{IMAGE_EFFECTS, LIGHT_EFFECTS, Resources, SKY, names};
use crate::panels::{EffectCommand, panels};
use crate::scene_pass::ScenePass;

/// Tous les effets sont toujours dans le graphe. Le jeu cache les autres avec `SceneView::disabled_passes`.
///
/// C'est commode pour les comparer, mais un vrai jeu n'ajoute que ceux dont il se sert : même caché, chacun garde son image en mémoire et coûte une
/// copie.
pub struct EffectRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl EffectRenderer {
    pub fn new(context: &RenderContext, updates: AssetUpdates, commands: CommandSender<EffectCommand>) -> Result<Self, GameError> {
        let resources = Resources {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
        };

        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let scene = graph.create_image("scène", HDR_FORMAT);
        // Celle du moteur, `graph.depth()`, ne se lit pas dans un shader.
        let depth = graph.create_image("profondeur lisible", context.depth_format);
        graph.set_background(scene, SKY.extend(1.0).to_array());

        // scène ──▶ effets de lumière ──▶ tone mapping ──▶ effets d'image ──▶ interface ──▶ fenêtre
        graph.add_pass(ScenePass::new(context, &resources, scene, depth)?)?;
        // Chaque effet lit l'image du précédent, et en écrit une nouvelle.
        let mut latest = scene;
        for (name, effect) in LIGHT_EFFECTS.1 {
            let target = graph.create_image(name, HDR_FORMAT);
            effect.add(context, &mut graph, latest, depth, target)?;
            latest = target;
        }

        let displayable = graph.create_image("image affichable", VkFormat::VK_FORMAT_R8G8B8A8_SRGB);
        graph.add_pass(FullScreenPass::tone_mapping(context, latest, displayable)?)?;
        latest = displayable;
        for (name, effect) in IMAGE_EFFECTS.iter().flat_map(|(_, effects)| *effects) {
            // Le dernier écrit directement dans la fenêtre.
            let is_last = Some(*name) == names().last();
            let target = if is_last { window } else { graph.create_image(name, VkFormat::VK_FORMAT_R8G8B8A8_SRGB) };
            effect.add(context, &mut graph, latest, depth, target)?;
            latest = target;
        }

        // Une faute dans un nom, et la case ne cacherait rien.
        let passes = graph.pass_names();
        for name in names() {
            assert!(passes.iter().any(|pass| pass == name), "aucune passe ne s'appelle « {name} »");
        }

        graph.add_pass(GuiPass::new(context, window, panels(commands))?)?;
        Ok(Self { resources, graph })
    }
}

impl Renderer for EffectRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.resources.meshes.update(frame)?;
        self.resources.textures.update(frame)?;
        self.resources.materials.update(frame, &self.resources.textures)?;
        self.graph.execute(frame, &self.resources)
    }
}
