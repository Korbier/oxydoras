//! Quatre lampes, de la plus faible à la plus forte, pour comparer les courbes de tone mapping :
//! `cargo run -p oxydoras-example --example 011_hdr`
//!
//! - Espace pour changer de courbe, dont le nom s'affiche dans la console ;
//! - R pour éclaircir l'image, F pour l'assombrir ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Le trajet de la lumière :
//! 1. `LitScenePass`, écrite par le jeu, dessine dans une image en `HDR_FORMAT`. Près de la dernière lampe, un mur blanc dépasse largement 1 ;
//! 2. `FullScreenPass::tone_mapping`, fournie par le moteur, multiplie la lumière selon l'exposition, puis la ramène entre 0 et 1 ;
//! 3. le jeu choisit la courbe et l'exposition dans `SceneView::tone_mapping`, à chaque frame.
//!
//! Les lampes sont celles de l'exemple, sans ombre ni reflet : le moteur n'a pas encore de lumières.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod lit_scene_pass;
mod renderer;

use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::asset::{Assets, Material};
use oxydoras_core::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Scene, SceneView, ToneCurve, ToneMapping, Transform};
use tracing::info;

use crate::lit_scene_pass::Lamp;
use crate::renderer::HdrRenderer;

/// Une par alcôve, de gauche à droite.
const LAMP_POWERS: [f32; 4] = [1.0, 4.0, 15.0, 50.0];
const LAMP_COLOR: Vec3 = Vec3::new(1.0, 0.93, 0.82);

const CURVES: [ToneCurve; 3] = [ToneCurve::Neutral, ToneCurve::Aces, ToneCurve::Reinhard];

struct Gallery {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    curve: usize,
    exposure: f32,
}

impl Gallery {
    fn new(assets: &Assets) -> Self {
        let mut scene = Scene::new();
        spawn_gallery(&mut scene, assets);

        let mut camera = Camera::new(Vec3::new(0.0, 2.8, 11.0));
        camera.look_at(Vec3::new(0.0, 1.4, 0.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, cameras, controller, curve: 0, exposure: 0.0 }
    }

    fn tone_mapping(&self) -> ToneMapping {
        ToneMapping { curve: CURVES[self.curve], exposure: self.exposure }
    }
}

fn lamp_position(index: usize) -> Vec3 {
    Vec3::new(index as f32 * 6.0 - 9.0, 3.0, 0.3)
}

/// Un long mur blanc, avec une lampe et trois boules de couleur dans chaque alcôve.
fn spawn_gallery(scene: &mut Scene, assets: &Assets) {
    let (cube, sphere) = (assets.meshes.shape(Shape::Cube), assets.meshes.shape(Shape::Sphere));
    let color = |red, green, blue| assets.materials.color(Vec3::new(red, green, blue));
    let (ground, wall, balls) = (color(0.25, 0.25, 0.27), color(0.7, 0.7, 0.7), [color(0.8, 0.08, 0.05), color(0.9, 0.45, 0.05), color(0.08, 0.25, 0.8)]);
    let mut spawn = |mesh, material, position: Vec3, scale: Vec3| _ = scene.world_mut().spawn((Appearance::new(mesh, material), Transform::from_translation(position).with_scale(scale)));

    spawn(cube, ground, Vec3::new(0.0, -0.1, 2.0), Vec3::new(24.4, 0.2, 8.0));
    spawn(cube, wall, Vec3::new(0.0, 2.0, -2.0), Vec3::new(24.4, 4.0, 0.2));
    for side in 0..5 {
        spawn(cube, wall, Vec3::new(side as f32 * 6.0 - 12.0, 2.0, -0.5), Vec3::new(0.2, 4.0, 3.0));
    }
    for (index, power) in LAMP_POWERS.into_iter().enumerate() {
        let lamp = lamp_position(index);
        let bulb = assets.materials.add(Material { base_color: Vec3::ZERO, emissive: LAMP_COLOR * power, ..Default::default() });
        spawn(sphere, bulb, lamp, Vec3::splat(0.35));
        for (place, ball) in balls.into_iter().enumerate() {
            spawn(sphere, ball, Vec3::new(lamp.x + (place as f32 - 1.0) * 1.7, 0.7, -0.4), Vec3::splat(1.4));
        }
    }
}

impl GameState for Gallery {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        let input = &frame.input;
        if input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        let before = self.tone_mapping();
        if input.is_key_pressed(KeyCode::Space) {
            self.curve = (self.curve + 1) % CURVES.len();
        }
        if input.is_key_pressed(KeyCode::KeyR) {
            self.exposure += 0.5;
        }
        if input.is_key_pressed(KeyCode::KeyF) {
            self.exposure -= 0.5;
        }
        let after = self.tone_mapping();
        if after != before {
            info!("Courbe {:?}, exposition {:+}", after.curve, after.exposure);
        }
        self.controller.update(&mut self.cameras, input, frame.elapsed);
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        view.tone_mapping = self.tone_mapping();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : HDR et tone mapping".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    let lamps = LAMP_POWERS.into_iter().enumerate().map(|(index, power)| Lamp::new(lamp_position(index), LAMP_COLOR * power)).collect();
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Gallery::new(&assets)), |context| Ok(Box::new(HdrRenderer::new(context, updates, lamps)?))).run()?;
    Ok(())
}
