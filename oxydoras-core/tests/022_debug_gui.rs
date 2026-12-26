//! Exemple : afficher une interface de débogage par-dessus le jeu.
//!
//! Le jeu décrit ses panneaux à chaque frame, `Gui` les transforme en triangles, et une `GuiPass` les dessine. Dans un jeu, `Application` fait
//! le lien entre les deux ; ici, le test s'en charge.

mod common;
#[path = "common/image_copy.rs"]
mod image_copy;
#[path = "common/picture.rs"]
mod picture;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use image_copy::ImageCopy;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::game_state::{GameState, GameStateCommands, GameStateManager};
use oxydoras_core::gui::imgui::{Condition, WindowFlags};
use oxydoras_core::gui::{Gui, Ui};
use oxydoras_core::render::graph::{GraphImage, RenderGraph};
use oxydoras_core::render::passes::{FullScreenPass, GuiPass};
use oxydoras_core::render::{RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_vulkan::toolkit::context::device::DeviceDescription;
use picture::{FORMAT, Picture, draw_views};

const COPY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/copy.frag.spv");
const SIZE: (u32, u32) = (64, 32);
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// Dear ImGui n'accepte qu'un thread à la fois, et les tests d'un fichier en ont un chacun.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// L'interface sur un fond bleu, dans une image que le test relit.
struct GuiRenderer {
    graph: RenderGraph,
    result: GraphImage,
    copy: ImageCopy,
}

impl GuiRenderer {
    fn new(context: &RenderContext, picture: Picture) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let result = graph.create_image("résultat", FORMAT);
        graph.set_background(result, [0.0, 0.0, 1.0, 1.0]);
        graph.add_pass(GuiPass::new(context, result)?)?;
        graph.add_pass(FullScreenPass::new(context, "affichage", COPY.as_ref(), result, window)?)?;
        Ok(Self { graph, result, copy: ImageCopy::new(context, picture, COPY)? })
    }
}

impl Renderer for GuiRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.graph.execute(frame, &())?;
        self.copy.draw(frame, self.graph.image(self.result).expect("créée par `execute`"))
    }
}

/// Dessine les panneaux de `build` pendant plusieurs frames, et renvoie la dernière. `build` reçoit le numéro de la frame.
fn draw_gui(build: impl Fn(&Ui, u32)) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    let create = |context: &RenderContext, _, picture| GuiRenderer::new(context, picture);
    draw_views(DeviceDescription::default(), SIZE, create, |_, draw| {
        let mut gui = Gui::new()?;
        for index in 0..5 {
            gui.set_screen(SIZE.0 as f32, SIZE.1 as f32, Duration::from_millis(16));
            let frame = gui.build(|ui| {
                build(ui, index);
                Ok(())
            })?;
            // Une frame perdue, comme quand la fenêtre change de taille : ses demandes de textures reviennent à la suivante.
            if index == 0 {
                gui.finish(frame)?;
                continue;
            }
            let view = SceneView { gui: Some(frame), ..Default::default() };
            draw(&view)?;
            gui.finish(view.gui.expect("donnée juste au-dessus"))?;
        }
        Ok(())
    })
}

fn pixel(pixels: &[[u8; 4]], x: u32, y: u32) -> [u8; 4] {
    pixels[(y * SIZE.0 + x) as usize]
}

fn assert_close(pixel: [u8; 4], expected: [u8; 4]) {
    assert!(pixel.iter().zip(expected).all(|(value, expected)| value.abs_diff(expected) <= 1), "{pixel:?} au lieu de {expected:?}");
}

/// Les couleurs de l'interface sont en sRGB : 0,5 donne 0,214 de lumière, que la fenêtre reconvertit en 0,5.
#[test]
fn draws_over_the_game_with_the_right_colors() -> Result<(), CoreError> {
    let _guard = one_at_a_time();
    let pixels = draw_gui(|ui, _| {
        let drawing = ui.get_background_draw_list();
        drawing.add_rect([-10.0, 0.0], [16.0, 16.0], [0.5, 1.0, 0.0, 1.0]).filled(true).build();
        // À moitié transparent, donc mélangé au bleu.
        drawing.add_rect([32.0, 0.0], [48.0, 16.0], [1.0, 0.0, 0.0, 0.5]).filled(true).build();
    })?;
    let Some(pixels) = pixels else { return Ok(()) };
    assert_close(pixel(&pixels, 8, 8), [55, 255, 0, 255]);
    assert_close(pixel(&pixels, 40, 8), [128, 0, 127, 255]);
    assert_eq!(pixel(&pixels, 24, 8), BLUE, "le jeu reste visible autour");
    assert_eq!(pixel(&pixels, 8, 24), BLUE);
    Ok(())
}

/// Dear ImGui dessine ses lettres au fur et à mesure : une lettre nouvelle change la texture pendant que le GPU lit encore l'ancienne.
#[test]
fn draws_letters_as_they_come() -> Result<(), CoreError> {
    let _guard = one_at_a_time();
    let text = |letters: &'static str| {
        draw_gui(move |ui, frame| {
            // Le panneau dépasse de l'écran à gauche et en haut.
            let flags = WindowFlags::NO_DECORATION | WindowFlags::NO_BACKGROUND;
            ui.window("texte").position([-6.0, -4.0], Condition::Always).size([100.0, 60.0], Condition::Always).flags(flags).build(|| {
                ui.text(if frame < 3 { "Wm" } else { letters });
            });
        })
    };
    let (Some(first), Some(second), Some(empty)) = (text("éàç")?, text("XYZ")?, text(" ")?) else {
        return Ok(());
    };
    let lit = |pixels: &[[u8; 4]]| pixels.iter().filter(|pixel| pixel[0] > 60).count();
    assert!(lit(&first) > 10, "{} pixels clairs", lit(&first));
    assert!(lit(&second) > 10, "{} pixels clairs", lit(&second));
    assert_ne!(first, second);
    assert_eq!(lit(&empty), 0);
    Ok(())
}

/// Le moteur demande leurs panneaux aux états visibles, du plus bas au plus haut.
#[test]
fn asks_every_visible_state() -> Result<(), CoreError> {
    struct State {
        name: &'static str,
        hides_below: bool,
        next: Option<Box<State>>,
        calls: Rc<RefCell<Vec<&'static str>>>,
    }

    impl GameState for State {
        fn update(&mut self, _step: Duration, commands: &mut GameStateCommands) -> Result<(), GameError> {
            if let Some(next) = self.next.take() {
                commands.push(next);
            }
            Ok(())
        }

        fn build_gui(&mut self, ui: &Ui) -> Result<(), GameError> {
            ui.window(self.name).build(|| self.calls.borrow_mut().push(self.name));
            Ok(())
        }

        fn blocks_render_below(&self) -> bool {
            self.hides_below
        }
    }

    let _guard = one_at_a_time();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let state = |name, hides_below, next| Box::new(State { name, hides_below, next, calls: calls.clone() });
    let mut states = GameStateManager::new(state("menu", false, Some(state("jeu", true, Some(state("pause", false, None))))))?;
    let mut gui = Gui::new()?;
    for expected in [&["menu"][..], &["jeu"], &["jeu", "pause"]] {
        gui.set_screen(640.0, 480.0, Duration::from_millis(16));
        let frame = gui.build(|ui| states.build_gui(ui))?;
        gui.finish(frame)?;
        assert_eq!(calls.take(), expected);
        states.update(Duration::from_millis(16))?;
    }
    Ok(())
}
