//! Exemple : afficher une interface de débogage par-dessus le jeu.
//!
//! Une `GuiPass` appelle à chaque frame la fonction qui décrit les panneaux. Cette fonction ne voit que la `SceneView`, et parle au jeu par un
//! canal.

mod common;
#[path = "common/image_copy.rs"]
mod image_copy;
#[path = "common/picture.rs"]
mod picture;

use std::sync::mpsc::channel;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use image_copy::ImageCopy;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::application::game_state::FrameContext;
use oxydoras_core::rendering::debug::imgui::{Condition, WindowFlags};
use oxydoras_core::rendering::debug::Ui;
use oxydoras_core::input::{ElementState, Input, KeyCode, MouseButton};
use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
use oxydoras_core::rendering::passes::{FullScreenPass, GuiPass};
use oxydoras_core::rendering::{RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use picture::{FORMAT, Picture, draw_views};
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, WindowEvent};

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
    fn new(context: &RenderContext, picture: Picture, panels: impl FnMut(&Ui, &SceneView) + 'static) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let result = graph.create_image("résultat", FORMAT);
        graph.set_background(result, [0.0, 0.0, 1.0, 1.0]);
        graph.add_pass(GuiPass::new(context, result, panels)?)?;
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

/// Dessine les panneaux une fois par élément de `frames`, et renvoie la dernière image.
fn draw_gui(frames: Vec<FrameContext>, panels: impl FnMut(&Ui, &SceneView) + 'static) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    let create = |context: &RenderContext, _, picture| GuiRenderer::new(context, picture, panels);
    draw_views(DeviceDescription::default(), SIZE, create, |_, draw| {
        for (index, frame) in (0..).zip(frames) {
            // Rempli par le moteur dans un jeu.
            draw(&SceneView { frame: FrameContext { index, elapsed: Duration::from_millis(16), ..frame }, ..Default::default() })?;
        }
        Ok(())
    })
}

/// Des frames où le joueur ne touche à rien.
fn idle(count: usize) -> Vec<FrameContext> {
    vec![FrameContext::default(); count]
}

fn move_cursor(input: &mut Input, x: f64, y: f64) {
    input.window_event(&WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position: PhysicalPosition::new(x, y) });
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
    let pixels = draw_gui(idle(2), |ui, _| {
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
        draw_gui(idle(5), move |ui, view| {
            // Le panneau dépasse de l'écran à gauche et en haut.
            let flags = WindowFlags::NO_DECORATION | WindowFlags::NO_BACKGROUND;
            ui.window("texte").position([-6.0, -4.0], Condition::Always).size([100.0, 60.0], Condition::Always).flags(flags).build(|| {
                ui.text(if view.frame.index < 3 { "Wm" } else { letters });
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

/// Un panneau lit la vue, et demande ses changements par un canal. Il ne connaît pas le jeu.
#[test]
fn sends_commands_to_the_game() -> Result<(), CoreError> {
    #[derive(Debug, PartialEq)]
    enum Command {
        Jump,
        Rename(String),
        /// La souris est sur un panneau : ce que le jeu fait d'un clic est à lui de le choisir.
        MouseOnPanel,
    }

    let _guard = one_at_a_time();
    let (sender, receiver) = channel();
    let mut name = String::new();
    let panels = move |ui: &Ui, view: &SceneView| {
        ui.window("jeu").position([0.0, 0.0], Condition::Always).size([64.0, 32.0], Condition::Always).flags(WindowFlags::NO_DECORATION).build(|| {
            ui.set_cursor_pos([0.0, 0.0]);
            if ui.button_with_size("saut", [32.0, 32.0]) {
                sender.send(Command::Jump).unwrap();
            }
            ui.set_cursor_pos([34.0, 0.0]);
            if ui.input_text("##nom", &mut name).build() {
                sender.send(Command::Rename(name.clone())).unwrap();
            }
        });
        if ui.io().want_capture_mouse() && view.frame.input.is_mouse_button_pressed(MouseButton::Left) {
            sender.send(Command::MouseOnPanel).unwrap();
        }
    };

    // Ce que la fenêtre envoie, frame par frame.
    let mut input = Input::default();
    let mut frames = Vec::new();
    let mut play = |events: &dyn Fn(&mut Input), count| {
        events(&mut input);
        frames.extend((0..count).map(|_| FrameContext { input: input.take_view(), ..Default::default() }));
    };
    let click = |input: &mut Input| {
        input.mouse_button_event(MouseButton::Left, ElementState::Pressed);
        input.mouse_button_event(MouseButton::Left, ElementState::Released);
    };
    // Appuyé et relâché dans la même frame : le bouton doit le voir quand même.
    play(&|input| move_cursor(input, 10.0, 10.0), 3);
    play(&click, 4);
    // Dans le champ : du texte, puis la touche qui efface.
    play(&|input| move_cursor(input, 50.0, 8.0), 3);
    play(&click, 4);
    play(&|input| input.text_typed("éa\r"), 3);
    play(&|input| input.key_event(KeyCode::Backspace, ElementState::Pressed), 2);

    if draw_gui(frames, panels)?.is_none() {
        return Ok(());
    }
    let expected = [Command::MouseOnPanel, Command::Jump, Command::MouseOnPanel, Command::Rename("éa".into()), Command::Rename("é".into())];
    assert_eq!(receiver.try_iter().collect::<Vec<_>>(), expected);
    Ok(())
}

/// Sur un écran réglé à 200 %, tout est deux fois plus grand, et la souris vise toujours juste.
#[test]
fn follows_the_scale_of_the_screen() -> Result<(), CoreError> {
    let _guard = one_at_a_time();
    let (sender, receiver) = channel();
    let mut input = Input::default();
    move_cursor(&mut input, 30.0, 10.0);
    let frame = FrameContext { input: input.take_view(), scale_factor: 2.0, ..Default::default() };
    let pixels = draw_gui(vec![frame; 2], move |ui, _| {
        ui.get_background_draw_list().add_rect([0.0, 0.0], [16.0, 16.0], [1.0, 0.0, 0.0, 1.0]).filled(true).build();
        sender.send(ui.io().mouse_pos()).unwrap();
    })?;
    let Some(pixels) = pixels else { return Ok(()) };
    assert_eq!(pixel(&pixels, 30, 30), [255, 0, 0, 255]);
    assert_eq!(pixel(&pixels, 34, 30), BLUE);
    assert_eq!(receiver.try_iter().last(), Some([15.0, 5.0]));
    Ok(())
}
