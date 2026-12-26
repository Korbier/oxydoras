//! Un village dessiné en trois passes : la scène, ses contours, puis un effet de vieille photo :
//! `cargo run -p oxydoras-example --example 010_render_graph`
//!
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Le trajet d'une image :
//! 1. `ScenePass`, écrite par le jeu, dessine les objets dans une image, au lieu de la fenêtre ;
//! 2. deux `FullScreenPass`, fournies par le moteur, lisent l'image précédente et écrivent la suivante. Pour un effet à toi,
//!    `FullScreenPass::new` prend ton propre shader ;
//! 3. la dernière écrit dans la fenêtre.
//!
//! `renderer.rs` décrit cet enchaînement en quelques lignes. Pour voir la scène sans effet, y donner `window` à `ScenePass` et enlever les deux
//! autres passes.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;
mod scene_pass;

use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::asset::Assets;
use oxydoras_core::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Scene, SceneView, Transform};

use crate::renderer::GraphRenderer;

struct Village {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Village {
    fn new(assets: &Assets) -> Self {
        let mut scene = Scene::new();
        spawn_village(&mut scene, assets);

        let mut camera = Camera::new(Vec3::new(5.0, 4.5, 13.0));
        camera.look_at(Vec3::new(0.0, 1.0, 0.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, cameras, controller }
    }
}

/// Des maisons autour d'un arbre, faites de cubes et de sphères.
fn spawn_village(scene: &mut Scene, assets: &Assets) {
    let (cube, sphere) = (assets.meshes.shape(Shape::Cube), assets.meshes.shape(Shape::Sphere));
    let color = |red, green, blue| assets.materials.color(Vec3::new(red, green, blue));
    let (grass, wall, roof, door, trunk, leaves) = (color(0.3, 0.5, 0.2), color(0.8, 0.75, 0.6), color(0.6, 0.2, 0.12), color(0.25, 0.13, 0.07), color(0.3, 0.18, 0.08), color(0.15, 0.4, 0.12));
    let mut spawn = |mesh, material, transform: Transform| _ = scene.world_mut().spawn((Appearance::new(mesh, material), transform));

    spawn(cube, grass, Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(60.0, 0.2, 60.0)));
    spawn(cube, trunk, Transform::from_translation(Vec3::Y).with_scale(Vec3::new(0.4, 2.0, 0.4)));
    for (x, y, z, size) in [(0.0, 2.8, 0.0, 2.2), (0.7, 2.3, 0.4, 1.5), (-0.7, 2.4, -0.2, 1.6)] {
        spawn(sphere, leaves, Transform::from_translation(Vec3::new(x, y, z)).with_scale(Vec3::splat(size)));
    }

    for (x, z, angle) in [(-5.0, -2.0, 0.5_f32), (-1.0, -6.0, 0.1), (4.5, -4.0, -0.5), (-7.5, -8.0, 0.4), (8.0, -9.0, -0.3)] {
        let turn = Quat::from_rotation_y(angle);
        let place = |offset: Vec3| Transform::from_translation(Vec3::new(x, 0.0, z) + turn * offset).with_rotation(turn);
        spawn(cube, wall, place(Vec3::Y).with_scale(Vec3::new(3.0, 2.0, 2.4)));
        // Un cube posé sur une arête, à moitié caché par les murs.
        let tilt = Quat::from_rotation_x(45_f32.to_radians());
        spawn(cube, roof, place(Vec3::Y * 2.0).with_rotation(turn * tilt).with_scale(Vec3::new(3.3, 1.8, 1.8)));
        spawn(cube, door, place(Vec3::new(0.0, 0.7, 1.2)).with_scale(Vec3::new(0.7, 1.4, 0.1)));
    }
}

impl GameState for Village {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : render graph".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Village::new(&assets)), |context| Ok(Box::new(GraphRenderer::new(context, updates)?))).run()?;
    Ok(())
}
