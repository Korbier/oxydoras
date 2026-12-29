//! Un anneau de 5 000 rochers, tous différents, dessinés avec une seule commande :
//! `cargo run --release -p oxydoras-example --example 1007_indirect_draw`
//!
//! Le CPU écrit les 5 000 dessins dans un buffer, et le GPU les lit lui-même. `GpuMeshes::draw`, dans le `Renderer`, s'occupe de tout. Pour
//! comparer avec 5 000 commandes séparées, ajouter ` -- direct` à la fin de la ligne : l'image est la même, et seul le temps change.
//!
//! La console dit quel dessin est vraiment utilisé, puis, chaque seconde, où passe le temps d'une image. Le dessin indirect soulage surtout
//! le CPU : comparer ses « commandes ». Si le GPU est le plus lent des deux, le temps par image ne change pas.
//!
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;
mod summary;

use std::env;
use std::f32::consts::TAU;
use std::sync::Arc;

use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::application::config::{EngineConfig, RendererConfig, WindowConfig};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::debug::StatsOverlay;
use oxydoras_core::rendering::mesh::{Mesh, Shape};
use oxydoras_core::rendering::{RenderContext, Renderer};
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Scene, SceneView, Transform};
use oxydoras_core::application::stats::Stats;
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};
use tracing::{info, warn};

use crate::renderer::ObjectsRenderer;
use crate::summary::summary;

const ROCKS: u32 = 5_000;

struct Ring {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    /// Les dernières mesures écrites dans la console.
    shown_stats: Arc<Stats>,
}

impl Ring {
    fn new(assets: &Assets) -> Result<Self, CoreError> {
        let mut scene = Scene::new();
        let world = scene.world_mut();
        world.spawn((Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::new(0.8, 0.5, 0.2))), Transform::default().with_scale(Vec3::splat(12.0))));
        for index in 0..ROCKS {
            let random = |salt| random(index * 8 + salt);
            // Chacun a son propre mesh : c'est là que le dessin indirect aide. Avec le même mesh pour tous, un seul appel direct suffirait.
            let mesh = assets.meshes.add(rock(index))?;
            let material = assets.materials.color(Vec3::new(0.35, 0.3, 0.27) * (0.6 + random(0)));

            let distance = 12.0 + 14.0 * random(1);
            let direction = Quat::from_rotation_y(random(2) * TAU) * Vec3::X;
            let transform = Transform::from_translation(direction * distance + Vec3::Y * (random(3) - 0.5)).with_scale(Vec3::splat(0.15 + 0.5 * random(4)));
            world.spawn((Appearance::new(mesh, material), transform));
        }

        let mut camera = Camera::new(Vec3::new(0.0, 12.0, 32.0));
        camera.look_at(Vec3::ZERO);
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Ok(Self { scene, cameras, controller, shown_stats: Arc::default() })
    }
}

/// Une sphère bosselée. Chaque `index` en donne une autre.
fn rock(index: u32) -> Mesh {
    let phase = random(index) * 100.0;
    let radius = |direction: Vec3| 0.5 + 0.1 * (direction.x * 4.0 + phase).sin() * (direction.y * 3.0 - phase).cos() + 0.08 * (direction.z * 5.0 + phase * 2.0).sin();
    // Nul à la surface, positif dehors : la normale va dans le sens où il monte le plus vite.
    let outside = |point: Vec3| point.length() - radius(point.normalize());

    let mut mesh = Mesh::sphere(8);
    for vertex in &mut mesh.vertices {
        let direction = vertex.normal;
        let position = direction * radius(direction);
        let slope = |axis: Vec3| outside(position + axis * 0.01) - outside(position - axis * 0.01);
        vertex.position = position;
        vertex.normal = Vec3::new(slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z)).normalize();
    }
    mesh
}

/// Un nombre entre 0 et 1, toujours le même pour un même `seed`.
fn random(seed: u32) -> f32 {
    let mut bits = seed.wrapping_add(1).wrapping_mul(0x9E37_79B9);
    bits = (bits ^ (bits >> 16)).wrapping_mul(0x85EB_CA6B);
    bits = (bits ^ (bits >> 13)).wrapping_mul(0xC2B2_AE35);
    (bits ^ (bits >> 16)) as f32 / u32::MAX as f32
}

impl GameState for Ring {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);

        // Le moteur en donne de nouvelles chaque seconde. Pendant la première, il n'y en a pas encore.
        let stats = &frame.stats;
        if !stats.frame.average.is_zero() && !Arc::ptr_eq(stats, &self.shown_stats) {
            info!("{}", summary(stats));
            self.shown_stats = stats.clone();
        }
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
    print_controls(&[FREE_CAMERA, STATS, QUIT]);
    println!("Au lancement, ajouter ` -- direct` à la fin de la ligne pour comparer avec une commande de dessin par rocher.\n");

    let enable_indirect_draw = env::args().nth(1).as_deref() != Some("direct");
    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : dessin indirect".to_string(), width: 1280, height: 720, ..Default::default() },
        // Sans attendre l'écran, pour voir le vrai temps d'une image.
        renderer: RendererConfig { enable_indirect_draw, enable_vsync: false, ..Default::default() },
    };
    let (assets, updates) = Assets::new();
    let create_renderer = move |context: &RenderContext| -> Result<Box<dyn Renderer>, GameError> {
        // Ce que `GpuMeshes::draw` fera vraiment, et pas seulement ce qui est demandé dans la configuration.
        match (enable_indirect_draw, context.device.can_draw_indirect()) {
            (_, true) => info!("Dessin indirect : une seule commande pour tous les objets"),
            (false, false) => info!("Dessin direct : une commande par objet"),
            (true, false) => warn!("Dessin direct : une commande par objet, car ce GPU ne sait pas faire de dessin indirect"),
        }
        // Le `Renderer` n'a pas de render graph : `StatsOverlay` le mesure, et ajoute la fenêtre que F1 ouvre.
        Ok(Box::new(StatsOverlay::new(context, ObjectsRenderer::new(context, updates)?)?))
    };
    Application::new(config, Box::new(Ring::new(&assets)?), create_renderer).run()?;
    Ok(())
}
