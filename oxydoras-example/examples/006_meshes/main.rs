//! Un terrain dont le jeu calcule lui-même les sommets : `cargo run -p oxydoras-example --example 006_meshes`
//!
//! - Espace pour changer de terrain ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! La vie d'un mesh :
//! 1. le jeu remplit un `Mesh`, ici dans `terrain` ;
//! 2. `Meshes::add` l'envoie au GPU et rend un handle, que l'entité garde dans son `Appearance` ;
//! 3. `Meshes::remove` rend sa place, que le terrain suivant pourra prendre.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

// Le `Renderer` de l'exemple 004 dessine n'importe quelle `SceneView` : il convient tel quel.
#[path = "../004_solar_system/renderer.rs"]
mod renderer;

use bevy_ecs::prelude::*;
use oxydoras_core::application::Application;
use oxydoras_core::asset::Meshes;
use oxydoras_core::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::{Vec2, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::mesh::{Mesh, Shape, Vertex};
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Scene, SceneView, Transform};

use crate::renderer::ObjectsRenderer;

/// La largeur du terrain, en mètres.
const SIZE: f32 = 20.0;
/// En combien de carrés il est découpé, dans chaque sens.
const CELLS: u32 = 100;

const GRASS: Vec3 = Vec3::new(0.15, 0.4, 0.12);

struct Hills {
    scene: Scene,
    meshes: Meshes,
    ground: Entity,
    /// Repère la plus haute colline.
    ball: Entity,
    seed: u32,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Hills {
    fn new(meshes: Meshes) -> Result<Self, CoreError> {
        let mut scene = Scene::new();
        let ground = scene.world_mut().spawn_empty().id();
        let ball = scene.world_mut().spawn(Appearance::new(meshes.shape(Shape::Sphere), Vec3::new(0.9, 0.2, 0.1))).id();

        let mut camera = Camera::new(Vec3::new(0.0, 11.0, 18.0));
        camera.look_at(Vec3::ZERO);
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());

        let mut hills = Self { scene, meshes, ground, ball, seed: 0, cameras, controller };
        hills.change_terrain()?;
        Ok(hills)
    }

    fn change_terrain(&mut self) -> Result<(), CoreError> {
        self.seed += 1;
        let mesh = terrain(self.seed);
        // Après `add`, le moteur garde le mesh pour lui : ce que le jeu veut en savoir, il le lit avant.
        let highest = mesh.vertices.iter().map(|vertex| vertex.position).max_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or_default();
        let new = Appearance::new(self.meshes.add(mesh)?, GRASS);

        let world = self.scene.world_mut();
        world.entity_mut(self.ball).insert(Transform::from_translation(highest + Vec3::Y * 0.5));
        let old = world.get::<Appearance>(self.ground).copied();
        world.entity_mut(self.ground).insert(new);
        if let Some(old) = old {
            self.meshes.remove(old.mesh);
        }
        Ok(())
    }
}

/// Une grille de sommets, chacun à la hauteur de la colline à cet endroit.
fn terrain(seed: u32) -> Mesh {
    let height = |x: f32, z: f32| {
        let shift = seed as f32 * 1.7;
        1.2 * (x * 0.45 + shift).sin() * (z * 0.4 - shift * 0.6).cos() + 0.4 * (x * 1.1 - shift).cos() * (z * 0.9 + shift).sin()
    };

    let mut mesh = Mesh::default();
    for row in 0..=CELLS {
        for column in 0..=CELLS {
            let uv = Vec2::new(column as f32, row as f32) / CELLS as f32;
            let (x, z) = ((uv.x - 0.5) * SIZE, (uv.y - 0.5) * SIZE);
            // La pente, mesurée juste à côté dans les deux directions, donne la normale.
            let step = 0.01;
            let slope_x = (height(x + step, z) - height(x - step, z)) / (2.0 * step);
            let slope_z = (height(x, z + step) - height(x, z - step)) / (2.0 * step);
            mesh.vertices.push(Vertex { position: Vec3::new(x, height(x, z), z), normal: Vec3::new(-slope_x, 1.0, -slope_z).normalize(), uv });
        }
    }

    // Deux triangles par carré, vus d'en haut dans le sens inverse des aiguilles d'une montre.
    let vertices_per_row = CELLS + 1;
    for row in 0..CELLS {
        for column in 0..CELLS {
            let far = row * vertices_per_row + column;
            let near = far + vertices_per_row;
            mesh.indices.extend([far, near, near + 1, near + 1, far + 1, far]);
        }
    }
    mesh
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

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : meshes".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `meshes`, le `Renderer` vide `updates`.
    let (meshes, updates) = Meshes::new();
    Application::new(config, Box::new(Hills::new(meshes)?), |context| Ok(Box::new(ObjectsRenderer::new(context, updates)?))).run()?;
    Ok(())
}
