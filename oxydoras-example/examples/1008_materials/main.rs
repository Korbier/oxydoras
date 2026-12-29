//! Une place éclairée par des lampes, où beaucoup d'objets se partagent quelques matériaux :
//! `cargo run -p oxydoras-example --example 1008_materials`
//!
//! - Espace pour repeindre les murs ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! La vie d'un matériau :
//! 1. le jeu remplit un `Material` ;
//! 2. `Materials::add` l'envoie au GPU et rend un handle, que les entités gardent dans leur `Appearance` ;
//! 3. `Materials::set` le change. Aucune entité n'est modifiée, et pourtant tous les murs changent d'un coup.
//!
//! Les lampes émettent leur couleur : elles restent vives du côté où la lumière n'arrive pas. Elles n'éclairent pas encore ce qui les entoure.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;

use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::{Assets, Handle, Material};
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::debug::StatsOverlay;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Scene, SceneView, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::ObjectsRenderer;

const PAINTS: [Vec3; 4] = [Vec3::new(0.5, 0.2, 0.12), Vec3::new(0.12, 0.3, 0.5), Vec3::new(0.5, 0.42, 0.2), Vec3::new(0.2, 0.4, 0.22)];

struct Square {
    scene: Scene,
    assets: Assets,
    wall: Handle<Material>,
    paint: usize,
    lamp: Handle<Material>,
    elapsed: Duration,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Square {
    fn new(assets: Assets) -> Self {
        let mut scene = Scene::new();
        let wall = assets.materials.add(Material { roughness: 0.9, ..Material::color(PAINTS[0]) });
        let lamp = assets.materials.add(lamp(0.0));
        spawn_square(&mut scene, &assets, wall, lamp);

        let mut camera = Camera::new(Vec3::new(0.0, 9.0, 17.0));
        camera.look_at(Vec3::ZERO);
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, assets, wall, paint: 0, lamp, elapsed: Duration::ZERO, cameras, controller }
    }
}

/// Une lampe dont la lumière respire lentement.
fn lamp(seconds: f32) -> Material {
    let brightness = 0.6 + 0.4 * (seconds * 2.0).sin();
    Material { base_color: Vec3::splat(0.1), emissive: Vec3::new(1.0, 0.75, 0.3) * brightness, ..Default::default() }
}

/// Un sol, seize blocs de mur tout autour, et neuf lampadaires.
fn spawn_square(scene: &mut Scene, assets: &Assets, wall: Handle<Material>, lamp: Handle<Material>) {
    let (cube, sphere) = (assets.meshes.shape(Shape::Cube), assets.meshes.shape(Shape::Sphere));
    let ground = assets.materials.color(Vec3::splat(0.12));
    let steel = assets.materials.add(Material { base_color: Vec3::splat(0.25), metallic: 1.0, roughness: 0.4, ..Default::default() });
    let mut spawn = |mesh, material, position: Vec3, scale: Vec3| _ = scene.world_mut().spawn((Appearance::new(mesh, material), Transform::from_translation(position).with_scale(scale)));

    spawn(cube, ground, Vec3::Y * -0.05, Vec3::new(20.0, 0.1, 20.0));
    for x in -2..=2 {
        for z in -2..=2 {
            let place = Vec3::new(x as f32, 0.0, z as f32) * 4.0;
            if x == -2 || x == 2 || z == -2 || z == 2 {
                spawn(cube, wall, place + Vec3::Y * 0.75, Vec3::new(3.0, 1.5, 3.0));
            } else {
                spawn(cube, steel, place + Vec3::Y, Vec3::new(0.15, 2.0, 0.15));
                spawn(sphere, lamp, place + Vec3::Y * 2.3, Vec3::splat(0.8));
            }
        }
    }
}

impl GameState for Square {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::Space) {
            self.paint = (self.paint + 1) % PAINTS.len();
            self.assets.materials.set(self.wall, Material { roughness: 0.9, ..Material::color(PAINTS[self.paint]) });
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.elapsed += step;
        // Neuf lampes, un seul changement.
        self.assets.materials.set(self.lamp, lamp(self.elapsed.as_secs_f32()));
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
    print_controls(&[&[("Espace", "repeindre les murs")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : matériaux".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    // Le `Renderer` n'a pas de render graph : `StatsOverlay` le mesure, et ajoute la fenêtre que F1 ouvre.
    Application::new(config, Box::new(Square::new(assets)), |context| Ok(Box::new(StatsOverlay::new(context, ObjectsRenderer::new(context, updates)?)?))).run()?;
    Ok(())
}
