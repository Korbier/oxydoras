//! Exemple : couper des passes du render graph pendant que le jeu tourne, pour voir ce que chacune apporte.
//!
//! La vue donne les noms des passes à couper. Le graphe reste le même : les passes suivantes trouvent toujours une image à lire.

mod common;
#[path = "common/image_copy.rs"]
mod image_copy;
#[path = "common/picture.rs"]
mod picture;

use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::mpsc::channel;
use std::time::Duration;

use image_copy::ImageCopy;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::application::game_state::FrameContext;
use oxydoras_core::rendering::debug::passes_window;
use oxydoras_core::input::{ElementState, Input, MouseButton};
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame, RenderGraph};
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{HDR_FORMAT, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use picture::{FORMAT, Picture, draw_views};
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, WindowEvent};

const COPY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/copy.frag.spv");
const SWAP_COLORS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/swap_colors.frag.spv");

/// Ne dessine rien, mais compte ses appels. L'image garde sa couleur de fond.
struct SkyPass {
    sky: GraphImage,
    calls: Rc<Cell<u32>>,
}

impl<S> Pass<S> for SkyPass {
    fn name(&self) -> &str {
        "ciel"
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.sky]
    }

    fn prepare(&mut self, _frame: &RenderFrame, _shared: &S) -> Result<(), GameError> {
        self.calls.update(|calls| calls + 1);
        Ok(())
    }

    fn record(&mut self, _frame: &PassFrame, _shared: &S) -> Result<(), GameError> {
        self.calls.update(|calls| calls + 1);
        Ok(())
    }
}

struct SwitchRenderer {
    graph: RenderGraph,
    result: GraphImage,
    copy: ImageCopy,
}

impl SwitchRenderer {
    fn new(context: &RenderContext, picture: Picture, calls: Rc<Cell<u32>>) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let sky = graph.create_image("ciel", HDR_FORMAT);
        let result = graph.create_image("résultat", FORMAT);
        graph.set_background(sky, [1.0, 0.0, 0.0, 1.0]);

        // Le ciel est rouge. « échange » en fait du bleu, puis « voile » remet le rouge par-dessus.
        graph.add_pass(SkyPass { sky, calls })?;
        graph.add_pass(FullScreenPass::new(context, "échange", SWAP_COLORS.as_ref(), sky, result)?)?;
        graph.add_pass(FullScreenPass::new(context, "voile", COPY.as_ref(), sky, result)?)?;
        graph.add_pass(FullScreenPass::new(context, "affichage", COPY.as_ref(), result, window)?)?;
        graph.add_pass(FullScreenPass::new(context, "affichage", COPY.as_ref(), result, window)?)?;
        assert_eq!(graph.pass_names(), ["ciel", "échange", "voile", "affichage"], "un nom en double n'y est qu'une fois");
        Ok(Self { graph, result, copy: ImageCopy::new(context, picture, COPY)? })
    }
}

impl Renderer for SwitchRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.graph.execute(frame, &())?;
        self.copy.draw(frame, self.graph.image(self.result).expect("créée par `execute`"))
    }
}

/// Dessine une frame par liste de passes à couper. Renvoie un pixel de la dernière, et le nombre d'appels à `SkyPass`.
fn draw_without(frames: &[&[&str]]) -> Result<Option<([u8; 4], u32)>, CoreError> {
    let calls = Rc::new(Cell::new(0));
    let sky_calls = calls.clone();
    let create = |context: &RenderContext, _, picture| SwitchRenderer::new(context, picture, sky_calls);
    let pixels = draw_views(DeviceDescription::default(), (4, 2), create, |_, draw| {
        frames.iter().try_for_each(|names| {
            let disabled_passes = names.iter().map(|name| name.to_string()).collect();
            draw(&SceneView { disabled_passes, ..Default::default() })
        })
    })?;
    Ok(pixels.map(|pixels| (pixels[0], calls.get())))
}

#[test]
fn cuts_a_pass() -> Result<(), CoreError> {
    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];

    let Some(all) = draw_without(&[&[]])? else { return Ok(()) };
    assert_eq!(all, (RED, 2));
    let cut = |frames: &[&[&str]]| draw_without(frames).map(Option::unwrap);
    assert_eq!(cut(&[&["voile"]])?, (BLUE, 2), "elle dessinait par-dessus : ce qui est dessous reste");
    assert_eq!(cut(&[&["échange", "voile"]])?, (RED, 2), "l'effet coupé recopie l'image");
    assert_eq!(cut(&[&["ciel", "voile"]])?, (BLUE, 0), "l'image est quand même effacée, sans appeler la passe");
    assert_eq!(cut(&[&["affichage", "inconnue"]])?, (RED, 2));
    // Coupée puis remise, alors que le GPU dessine encore les frames d'avant.
    assert_eq!(cut(&[&[], &["échange"], &["ciel"], &["échange", "voile"], &["voile"]])?, (BLUE, 8));
    Ok(())
}

#[test]
fn switches_from_a_window() -> Result<(), CoreError> {
    struct WindowRenderer(RenderGraph, GraphImage, ImageCopy);
    impl Renderer for WindowRenderer {
        fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
            self.0.execute(frame, &())?;
            self.2.draw(frame, self.0.image(self.1).expect("créée par `execute`"))
        }
    }

    let (sender, commands) = channel::<BTreeSet<String>>();
    let create = move |context: &RenderContext, _, picture| {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let result = graph.create_image("résultat", FORMAT);
        let names = ["contours", "vieille photo"].map(String::from);
        let panels = move |ui: &_, view: &_| {
            if let Some(disabled) = passes_window(ui, view, &names) {
                sender.send(disabled).unwrap();
            }
        };
        graph.add_pass(GuiPass::new(context, result, panels)?)?;
        graph.add_pass(FullScreenPass::new(context, "affichage", COPY.as_ref(), result, window)?)?;
        Ok(WindowRenderer(graph, result, ImageCopy::new(context, picture, COPY)?))
    };

    let mut history = Vec::new();
    let drawn = draw_views(DeviceDescription::default(), (340, 640), create, |_, draw| {
        let mut input = Input::default();
        let mut disabled_passes = BTreeSet::new();
        let mut play = |event: &dyn Fn(&mut Input)| {
            event(&mut input);
            (0..2).try_for_each(|_| {
                let frame = FrameContext { elapsed: Duration::from_millis(16), input: input.take_view(), ..Default::default() };
                draw(&SceneView { frame, disabled_passes: disabled_passes.clone(), ..Default::default() })?;
                // Comme l'état d'un jeu : il garde ce que le panneau demande.
                for disabled in commands.try_iter() {
                    history.push(disabled.iter().cloned().collect::<Vec<_>>());
                    disabled_passes = disabled;
                }
                Ok::<_, CoreError>(())
            })
        };
        for (x, y) in [(38.0, 494.0), (38.0, 517.0), (38.0, 494.0)] {
            play(&|input| input.window_event(&WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position: PhysicalPosition::new(x, y) }))?;
            play(&|input| input.mouse_button_event(MouseButton::Left, ElementState::Pressed))?;
            play(&|input| input.mouse_button_event(MouseButton::Left, ElementState::Released))?;
        }
        Ok(())
    })?;
    if drawn.is_some() {
        assert_eq!(history, [vec!["contours"], vec!["contours", "vieille photo"], vec!["vieille photo"]]);
    }
    Ok(())
}
