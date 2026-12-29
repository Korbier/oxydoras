//! Exemple : ouvrir la fenêtre des mesures avec F1, avec ou sans render graph.

mod common;
#[path = "common/image_copy.rs"]
mod image_copy;
#[path = "common/picture.rs"]
mod picture;

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use common::{assert_no_validation_message, create_context};
use image_copy::ImageCopy;
use oxydoras_core::application::game_state::FrameContext;
use oxydoras_core::application::stats::StatService;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::input::{ElementState, Input};
use oxydoras_core::rendering::debug::{StatsOverlay, StatsPanel};
use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{Presenter, PresenterDescription, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::vk::{VkImageLayout, VkRenderingAttachmentInfo};
use picture::{FORMAT, Picture, draw_views};

const COPY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/copy.frag.spv");
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// Dear ImGui n'accepte qu'un thread à la fois, et les tests d'un fichier en ont un chacun.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Des frames, où F1 est tenue dès la première si `press` est vrai.
fn frames(input: &mut Input, press: bool, count: usize) -> Vec<SceneView> {
    if press {
        input.key_event(StatsPanel::KEY, ElementState::Released);
        input.take_view();
        input.key_event(StatsPanel::KEY, ElementState::Pressed);
    }
    let view = |_| SceneView {
        frame: FrameContext { elapsed: Duration::from_millis(16), input: input.take_view(), ..Default::default() },
        ..Default::default()
    };
    (0..count).map(view).collect()
}

/// Un `Renderer` sans render graph, qui ne sait rien des mesures.
struct PlainRenderer;

impl Renderer for PlainRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let RenderFrame { commands, image, size, .. } = frame;
        commands.transition_image_layout(*image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(size, None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), [0.0, 0.0, 1.0, 1.0])]);
        commands.end_rendering();
        Ok(())
    }
}

#[test]
fn overlay_measures_and_opens_with_f1() -> Result<(), CoreError> {
    let _guard = one_at_a_time();
    let Some(context) = create_context()? else { return Ok(()) };
    let description = PresenterDescription { width: 640, height: 480, vsync: false, frames_in_flight: 2 };
    let create = |context: &RenderContext| -> Result<Box<dyn Renderer>, GameError> { Ok(Box::new(StatsOverlay::new(context, PlainRenderer)?)) };
    let stats = StatService::default();
    let mut presenter = Presenter::new(context, &description, Box::new(create))?.with_stat_service(stats.clone());
    let mut input = Input::default();

    // Les mesures du GPU pendant une seconde de quatre images.
    let mut draw_a_second = |press| -> Result<Vec<String>, CoreError> {
        for view in frames(&mut input, press, 4) {
            presenter.draw(640, 480, &view)?;
            stats.end_frame(Duration::from_millis(250));
        }
        let latest = stats.latest();
        assert!(latest.cpu.iter().any(|stat| stat.name == "rendu::commandes"), "{latest:?}");
        Ok(latest.gpu.iter().map(|stat| stat.name.clone()).collect())
    };
    assert_eq!(draw_a_second(false)?, ["scène"], "fermée, l'interface n'est pas dessinée");
    assert_eq!(draw_a_second(true)?, ["scène", "interface"], "la touche reste tenue : elle ne compte qu'une fois");
    assert_eq!(draw_a_second(false)?, ["scène", "interface"]);
    assert_eq!(draw_a_second(true)?, ["scène"]);

    drop(presenter); // attend le GPU
    assert_no_validation_message();
    Ok(())
}

/// Un panneau dans un render graph, sur un fond bleu, dans une image que le test relit.
struct PanelRenderer {
    graph: RenderGraph,
    result: GraphImage,
    copy: ImageCopy,
}

impl PanelRenderer {
    fn new(context: &RenderContext, picture: Picture, mut stats: StatsPanel) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let result = graph.create_image("résultat", FORMAT);
        graph.set_background(result, [0.0, 0.0, 1.0, 1.0]);
        graph.add_pass(GuiPass::new(context, result, move |ui, view| stats.show(ui, view))?)?;
        graph.add_pass(FullScreenPass::new(context, "affichage", COPY.as_ref(), result, window)?)?;
        Ok(Self { graph, result, copy: ImageCopy::new(context, picture, COPY)? })
    }
}

impl Renderer for PanelRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.graph.execute(frame, &())?;
        self.copy.draw(frame, self.graph.image(self.result).expect("créée par `execute`"))
    }
}

#[test]
fn panel_opens_with_f1_on_the_right() -> Result<(), CoreError> {
    let _guard = one_at_a_time();
    const WIDTH: u32 = 600;
    // Où la fenêtre se voit, au milieu de sa hauteur : à gauche de l'écran, puis à droite.
    let visible = |stats: StatsPanel, presses: usize| -> Result<Option<[bool; 2]>, CoreError> {
        let mut input = Input::default();
        let mut views: Vec<_> = (0..presses).flat_map(|_| frames(&mut input, true, 3)).collect();
        views.extend(frames(&mut input, false, 3));
        let create = |context: &RenderContext, _, picture| PanelRenderer::new(context, picture, stats);
        let pixels = draw_views(DeviceDescription::default(), (WIDTH, 480), create, |_, draw| views.iter().try_for_each(draw))?;
        Ok(pixels.map(|pixels| [100, WIDTH - 100].map(|x| pixels[(200 * WIDTH + x) as usize] != BLUE)))
    };
    let Some(closed) = visible(StatsPanel::default(), 0)? else { return Ok(()) };
    assert_eq!(closed, [false, false]);
    assert_eq!(visible(StatsPanel::default(), 1)?, Some([false, true]));
    assert_eq!(visible(StatsPanel::default(), 2)?, Some([false, false]));
    assert_eq!(visible(StatsPanel::opened(), 0)?, Some([false, true]));
    assert_eq!(visible(StatsPanel::opened(), 1)?, Some([false, false]));
    Ok(())
}
