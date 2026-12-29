//! Une cour pavée, des murs de brique et des caisses en bois, avec des textures calculées par le jeu :
//! `cargo run -p oxydoras-example --example 1009_textures`
//!
//! - Espace pour changer les briques ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! La vie d'une texture :
//! 1. le jeu fournit des pixels, ici avec `Texture::from_fn`. Lire une image dans un fichier viendra avec les modèles glTF ;
//! 2. `Textures::add` calcule les niveaux de mipmap, l'envoie au GPU et rend un handle ;
//! 3. un `Material` cite ce handle. Les objets, eux, ne connaissent que le matériau ;
//! 4. `Textures::remove` libère sa mémoire. Le jeu la remplace d'abord dans les matériaux.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;

use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::{Assets, Handle, Material, Texture};
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::{Quat, Vec2, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::debug::StatsOverlay;
use oxydoras_core::rendering::mesh::{Mesh, Shape};
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Scene, SceneView, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::ObjectsRenderer;

/// Le côté des textures, en pixels.
const SIZE: u32 = 512;

const BRICKS: [Vec3; 3] = [Vec3::new(165.0, 80.0, 60.0), Vec3::new(190.0, 165.0, 125.0), Vec3::new(95.0, 105.0, 120.0)];

struct Courtyard {
    scene: Scene,
    assets: Assets,
    bricks: Handle<Texture>,
    color: usize,
    wall: Handle<Material>,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Courtyard {
    fn new(assets: Assets) -> Result<Self, CoreError> {
        let mut scene = Scene::new();
        let bricks = assets.textures.add(bricks(BRICKS[0]))?;
        let wall = assets.materials.add(Material::textured(bricks));
        spawn_courtyard(&mut scene, &assets, wall)?;

        let mut camera = Camera::new(Vec3::new(3.0, 3.2, 9.0));
        camera.look_at(Vec3::new(0.0, 1.0, 0.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Ok(Self { scene, assets, bricks, color: 0, wall, cameras, controller })
    }

    fn change_bricks(&mut self) -> Result<(), CoreError> {
        self.color = (self.color + 1) % BRICKS.len();
        let old = std::mem::replace(&mut self.bricks, self.assets.textures.add(bricks(BRICKS[self.color]))?);
        self.assets.materials.set(self.wall, Material::textured(self.bricks));
        self.assets.textures.remove(old);
        Ok(())
    }
}

fn spawn_courtyard(scene: &mut Scene, assets: &Assets, wall: Handle<Material>) -> Result<(), CoreError> {
    let paving = assets.materials.add(Material::textured(assets.textures.add(paving())?));
    let planks = assets.textures.add(planks())?;
    let wood = assets.materials.add(Material::textured(planks));
    // La même texture, avec une autre teinte.
    let painted_wood = assets.materials.add(Material { base_color: Vec3::new(0.35, 0.6, 0.9), ..Material::textured(planks) });

    // Une répétition tous les deux mètres. La texture se prolonge seule au-delà de 1.
    let ground = assets.meshes.add(repeated(Mesh::terrain(40.0, 1, |_, _| 0.0), Vec2::splat(20.0)))?;
    let long_wall = assets.meshes.add(repeated(Mesh::cube(), Vec2::new(6.0, 1.5)))?;
    let cube = assets.meshes.shape(Shape::Cube);

    let mut spawn = |mesh, material, transform: Transform| _ = scene.world_mut().spawn((Appearance::new(mesh, material), transform));
    spawn(ground, paving, Transform::default());
    spawn(long_wall, wall, Transform::from_translation(Vec3::new(0.0, 1.5, -6.0)).with_scale(Vec3::new(12.0, 3.0, 0.4)));
    for side in [-1.0, 1.0] {
        let turned = Quat::from_rotation_y(90_f32.to_radians());
        spawn(long_wall, wall, Transform::from_translation(Vec3::new(side * 6.0, 1.5, 0.0)).with_rotation(turned).with_scale(Vec3::new(12.0, 3.0, 0.4)));
    }
    for (x, y, z, angle, material) in [(-3.0, 0.6, -3.0, 0.2_f32, wood), (-1.6, 0.6, -3.4, -0.1, painted_wood), (-2.4, 1.8, -3.2, 0.5, wood), (2.8, 0.6, -1.5, 0.7, painted_wood)] {
        spawn(cube, material, Transform::from_translation(Vec3::new(x, y, z)).with_rotation(Quat::from_rotation_y(angle)).with_scale(Vec3::splat(1.2)));
    }
    Ok(())
}

/// Le même mesh, où la texture se répète.
fn repeated(mut mesh: Mesh, times: Vec2) -> Mesh {
    mesh.vertices.iter_mut().for_each(|vertex| vertex.uv *= times);
    mesh
}

/// Huit rangées de quatre briques, une rangée sur deux décalée d'une demi-brique.
fn bricks(color: Vec3) -> Texture {
    let (width, height) = (SIZE / 4, SIZE / 8);
    Texture::from_fn(SIZE, SIZE, |x, y| {
        let row = y / height;
        let shifted = (x + row % 2 * width / 2) % SIZE;
        if shifted % width < 6 || y % height < 6 {
            return shade(Vec3::splat(185.0), 0.9 + 0.1 * noise(x, y));
        }
        shade(color, 0.75 + 0.3 * noise(shifted / width, row) + 0.1 * noise(x, y))
    })
}

/// Seize dalles de gris différents.
fn paving() -> Texture {
    let side = SIZE / 4;
    Texture::from_fn(SIZE, SIZE, |x, y| {
        let joint = x % side < 4 || y % side < 4;
        shade(Vec3::new(140.0, 138.0, 130.0), if joint { 0.45 } else { 0.8 + 0.25 * noise(x / side, y / side) + 0.1 * noise(x, y) })
    })
}

/// Cinq planches verticales, dans un cadre.
fn planks() -> Texture {
    let (border, width) = (SIZE / 10, SIZE / 5);
    Texture::from_fn(SIZE, SIZE, |x, y| {
        let edge = x.min(y).min(SIZE - 1 - x).min(SIZE - 1 - y);
        let gap = edge.abs_diff(border) < 3 || (edge > border && x % width < 3);
        // Les veines suivent la longueur de la planche.
        let grain = if edge < border { 0.2 * noise(x / 4, y / 4) } else { 0.25 * noise(x / 3, y / 64) };
        shade(Vec3::new(185.0, 135.0, 80.0), if gap { 0.35 } else { 0.75 + grain })
    })
}

fn shade(color: Vec3, brightness: f32) -> [u8; 4] {
    let [red, green, blue] = (color * brightness).to_array().map(|value| value as u8); // `as` arrête à 255
    [red, green, blue, 255]
}

/// Un nombre de 0 à 1, imprévisible mais toujours le même au même endroit.
fn noise(x: u32, y: u32) -> f32 {
    let mut hash = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
    ((hash ^ (hash >> 16)) & 0xffff) as f32 / 65_535.0
}

impl GameState for Courtyard {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::Space) {
            self.change_bricks()?;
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
    print_controls(&[&[("Espace", "changer les briques")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : textures".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    // Le `Renderer` n'a pas de render graph : `StatsOverlay` le mesure, et ajoute la fenêtre que F1 ouvre.
    Application::new(config, Box::new(Courtyard::new(assets)?), |context| Ok(Box::new(StatsOverlay::new(context, ObjectsRenderer::new(context, updates)?)?))).run()?;
    Ok(())
}
