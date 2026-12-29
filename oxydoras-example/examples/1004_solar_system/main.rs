//! Un système solaire, fait d'entités qui se suivent : `cargo run -p oxydoras-example --example 1004_solar_system`
//!
//! - H pour cacher ou montrer la planète, et tout ce qui la suit ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Un seul système, `spin`, fait tourner des entités sur elles-mêmes. Aucun code ne calcule d'orbite : elles viennent de la hiérarchie.
//!
//! Le chemin d'une entité jusqu'à l'écran :
//! 1. `update` fait avancer la `Scene`, donc les systèmes ;
//! 2. `build_view` lui demande la liste des objets à dessiner, dans la `SceneView` ;
//! 3. dans `renderer.rs`, le `Renderer` envoie cette liste au shader. Il ne sait rien des entités.
//!
//! Les formes et les matériaux, eux, passent une seule fois : `Assets` les envoie au `Renderer`, et les entités n'en gardent qu'un handle.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;

use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::debug::StatsOverlay;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Hidden, Scene, SceneView, SimulationStep, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::ObjectsRenderer;

/// Fait tourner une entité autour de son axe vertical, en radians par seconde. Ses enfants tournent avec elle.
#[derive(Component)]
struct Spin(f32);

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

struct SolarSystem {
    scene: Scene,
    planet: Entity,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl SolarSystem {
    fn new(assets: &Assets) -> Self {
        let mut scene = Scene::new();
        scene.add_systems(spin);
        let planet = spawn_solar_system(scene.world_mut(), assets);

        let mut camera = Camera::new(Vec3::new(0.0, 6.0, 12.0));
        camera.look_at(Vec3::ZERO);
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, planet, cameras, controller }
    }
}

/// Crée le soleil, une planète et sa lune, puis renvoie la planète.
///
/// ```text
/// soleil
/// orbite de la planète     tourne : elle emporte tout ce qui suit
/// └── planète              à 6 m du soleil
///     ├── globe            tourne sur lui-même
///     │   └── tour         posée sur l'équateur, elle montre que le globe tourne
///     └── orbite de la lune    penchée, et plus rapide
///         └── lune
/// ```
///
/// Les orbites et la planète n'ont pas d'`Appearance` : ce sont des points d'attache, invisibles. Le globe est à part, sinon la lune
/// tournerait aussi avec lui. Le soleil n'a pas d'enfants, car ils grandiraient avec lui.
fn spawn_solar_system(world: &mut World, assets: &Assets) -> Entity {
    let (sphere, cube) = (assets.meshes.shape(Shape::Sphere), assets.meshes.shape(Shape::Cube));
    let color = |r, g, b| assets.materials.color(Vec3::new(r, g, b));
    let at = |x, y, z| Transform::from_translation(Vec3::new(x, y, z));

    world.spawn((Transform::default().with_scale(Vec3::splat(4.0)), Appearance::new(sphere, color(1.0, 0.7, 0.2))));

    let planet_orbit = world.spawn((Transform::default(), Spin(0.4))).id();
    let planet = world.spawn((at(6.0, 0.0, 0.0), ChildOf(planet_orbit))).id();

    let globe = world.spawn((Transform::default().with_scale(Vec3::splat(1.5)), Spin(1.5), Appearance::new(sphere, color(0.2, 0.5, 1.0)), ChildOf(planet))).id();
    world.spawn((at(0.5, 0.0, 0.0).with_scale(Vec3::splat(0.2)), Appearance::new(cube, color(0.9, 0.3, 0.3)), ChildOf(globe)));

    // `Spin` tourne autour de l'axe de l'entité, penché avec elle.
    let moon_orbit = world.spawn((Transform::default().with_rotation(Quat::from_rotation_x(0.4)), Spin(2.0), ChildOf(planet))).id();
    world.spawn((at(1.8, 0.0, 0.0).with_scale(Vec3::splat(0.4)), Appearance::new(sphere, color(0.7, 0.7, 0.7)), ChildOf(moon_orbit)));

    planet
}

impl GameState for SolarSystem {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::KeyH) {
            let mut planet = self.scene.world_mut().entity_mut(self.planet);
            if planet.contains::<Hidden>() {
                planet.remove::<Hidden>();
            } else {
                planet.insert(Hidden);
            }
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
    print_controls(&[&[("H", "cacher ou montrer la planète et sa lune")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : système solaire".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    // Le `Renderer` n'a pas de render graph : `StatsOverlay` le mesure, et ajoute la fenêtre que F1 ouvre.
    Application::new(config, Box::new(SolarSystem::new(&assets)), |context| Ok(Box::new(StatsOverlay::new(context, ObjectsRenderer::new(context, updates)?)?))).run()?;
    Ok(())
}
