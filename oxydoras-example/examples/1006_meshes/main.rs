//! Un terrain dont le jeu choisit la hauteur en chaque point : `cargo run -p oxydoras-example --example 1006_meshes`
//!
//! - Espace pour changer de terrain ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! La vie d'un mesh :
//! 1. le jeu crée un `Mesh`, ici avec `Mesh::terrain` ; il pourrait aussi en remplir les sommets lui-même ;
//! 2. `Meshes::add` l'envoie au GPU et rend un handle, que l'entité garde dans son `Appearance` ;
//! 3. `Meshes::remove` rend sa place, que le terrain suivant pourra prendre.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;

use bevy_ecs::prelude::*;
use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::debug::StatsOverlay;
use oxydoras_core::rendering::mesh::{Mesh, Shape};
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Scene, SceneView, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::ObjectsRenderer;

/// La largeur du terrain, en mètres.
const SIZE: f32 = 20.0;
/// En combien de carrés il est découpé, dans chaque sens.
const CELLS: u32 = 100;

const GRASS: Vec3 = Vec3::new(0.15, 0.4, 0.12);

struct Hills {
    scene: Scene,
    assets: Assets,
    ground: Entity,
    /// Repère la plus haute colline.
    ball: Entity,
    seed: u32,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Hills {
    fn new(assets: Assets) -> Result<Self, CoreError> {
        let mut scene = Scene::new();
        let ground = scene.world_mut().spawn_empty().id();
        let ball = scene.world_mut().spawn(Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::new(0.9, 0.2, 0.1)))).id();

        let mut camera = Camera::new(Vec3::new(0.0, 11.0, 18.0));
        camera.look_at(Vec3::ZERO);
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());

        let mut hills = Self { scene, assets, ground, ball, seed: 0, cameras, controller };
        hills.change_terrain()?;
        Ok(hills)
    }

    fn change_terrain(&mut self) -> Result<(), CoreError> {
        self.seed += 1;
        let mesh = Mesh::terrain(SIZE, CELLS, hills(self.seed));
        // Après `add`, le moteur garde le mesh pour lui : ce que le jeu veut en savoir, il le lit avant.
        let highest = mesh.vertices.iter().map(|vertex| vertex.position).max_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or_default();
        let new = Appearance::new(self.assets.meshes.add(mesh)?, self.assets.materials.color(GRASS));

        let world = self.scene.world_mut();
        world.entity_mut(self.ball).insert(Transform::from_translation(highest + Vec3::Y * 0.5));
        let old = world.get::<Appearance>(self.ground).copied();
        world.entity_mut(self.ground).insert(new);
        if let Some(old) = old {
            self.assets.meshes.remove(old.mesh);
        }
        Ok(())
    }
}

/// La hauteur des collines. Chaque `seed` en donne d'autres.
fn hills(seed: u32) -> impl Fn(f32, f32) -> f32 {
    let shift = seed as f32 * 1.7;
    move |x, z| 1.2 * (x * 0.45 + shift).sin() * (z * 0.4 - shift * 0.6).cos() + 0.4 * (x * 1.1 - shift).cos() * (z * 0.9 + shift).sin()
}

impl GameState for Hills {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::Space) {
            self.change_terrain()?;
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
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
    print_controls(&[&[("Espace", "changer de terrain")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : meshes".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    // Le `Renderer` n'a pas de render graph : `StatsOverlay` le mesure, et ajoute la fenêtre que F1 ouvre.
    Application::new(config, Box::new(Hills::new(assets)?), |context| Ok(Box::new(StatsOverlay::new(context, ObjectsRenderer::new(context, updates)?)?))).run()?;
    Ok(())
}
