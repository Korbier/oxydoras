//! Un mur plat qui paraît en relief, grâce à une normal map : `cargo run -p oxydoras-example --example 1021_normal_maps`
//!
//! - R pour couper le relief, et le remettre ;
//! - P pour arrêter la lampe, et la relancer ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Le mur n'a que deux triangles. Regarde les joints quand la lampe passe : leur côté éclairé change avec elle. De près et de biais, le mur
//! redevient plat, car seule la lumière change, pas la forme.
//!
//! Le trajet d'une normal map :
//! 1. `bricks.rs` donne la hauteur de chaque pixel, et `Texture::normal_map` en fait des normales. Un vrai jeu lirait plutôt une image ;
//! 2. le jeu la met dans `Material::normal_map` ;
//! 3. `Meshes` calcule la tangente de chaque sommet : la direction de la droite de la texture ;
//! 4. `relief.vert` la tourne avec l'objet, et `relief.frag` appelle `read_surface`, de `material.glsl`, qui penche la normale avant l'éclairage.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod bricks;
mod relief_pass;
mod renderer;

use std::f32::consts::FRAC_PI_4;
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, Handle, Material};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Light, Scene, SceneView, SimulationStep, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::ReliefRenderer;

/// Passe devant le mur, de gauche à droite et retour. Contient le temps écoulé, en secondes.
#[derive(Component)]
struct Lamp(f32);

/// Les lampes s'arrêtent quand il vaut `true`.
#[derive(Resource)]
struct Paused(bool);

/// La boule tourne lentement sur elle-même, en radians par seconde.
#[derive(Component)]
struct Spin(f32);

fn move_lamps(step: Res<SimulationStep>, paused: Res<Paused>, mut lamps: Query<(&mut Lamp, &mut Transform)>) {
    if paused.0 {
        return;
    }
    for (mut lamp, mut transform) in &mut lamps {
        lamp.0 += step.0.as_secs_f32();
        transform.translation = lamp_position(lamp.0);
    }
}

fn lamp_position(time: f32) -> Vec3 {
    Vec3::new(3.5 * (time * 0.7).sin(), 2.6 + 0.6 * (time * 1.1).cos(), 1.4)
}

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

struct Wall {
    scene: Scene,
    assets: Assets,
    bricks: Handle<Material>,
    /// Avec sa normal map.
    description: Material,
    has_relief: bool,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Wall {
    fn new(assets: Assets) -> Result<Self, CoreError> {
        let description = Material {
            base_color_texture: Some(assets.textures.add(bricks::color())?),
            normal_map: Some(assets.textures.add(bricks::relief())?),
            roughness: 0.55,
            ..Default::default()
        };
        let bricks = assets.materials.add(description);

        let mut scene = Scene::new();
        // `chain` : les deux systèmes modifient des `Transform`, il faut donc choisir l'ordre.
        scene.add_systems((move_lamps, spin).chain());
        spawn(&mut scene, &assets, bricks);

        let mut camera = Camera::new(Vec3::new(1.0, 1.9, 5.6));
        camera.look_at(Vec3::new(0.3, 1.6, 0.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Ok(Self { scene, assets, bricks, description, has_relief: true, cameras, controller })
    }

    fn toggle_relief(&mut self) {
        self.has_relief = !self.has_relief;
        let normal_map = self.description.normal_map.filter(|_| self.has_relief);
        self.assets.materials.set(self.bricks, Material { normal_map, ..self.description });
    }
}

fn spawn(scene: &mut Scene, assets: &Assets, bricks: Handle<Material>) {
    let [square, cube, sphere] = [Shape::Square, Shape::Cube, Shape::Sphere].map(|shape| assets.meshes.shape(shape));
    let world = scene.world_mut();
    world.insert_resource(Paused(false));

    world.spawn((Appearance::new(square, bricks), Transform::from_translation(Vec3::Y * 2.0).with_scale(Vec3::new(8.0, 4.0, 1.0))));
    // Sur une boule, la droite de la texture change de direction partout : c'est là que servent les tangentes.
    world.spawn((Appearance::new(sphere, bricks), Transform::from_translation(Vec3::new(2.4, 0.9, 1.1)).with_scale(Vec3::splat(1.8)), Spin(0.3)));
    let floor = assets.materials.add(Material { base_color: Vec3::splat(0.25), roughness: 0.8, ..Default::default() });
    world.spawn((Appearance::new(cube, floor), Transform::from_translation(Vec3::new(0.0, -0.1, 3.0)).with_scale(Vec3::new(12.0, 0.2, 8.0))));

    let color = Vec3::new(1.0, 0.8, 0.55);
    let glow = assets.materials.add(Material { base_color: Vec3::ZERO, emissive: color * 8.0, ..Default::default() });
    world.spawn((Appearance::new(sphere, glow), Transform::from_translation(lamp_position(0.0)).with_scale(Vec3::splat(0.12)), Light::point(color, 5.0, 10.0), Lamp(0.0)));
    // Une faible lumière du ciel, pour voir ce que la lampe n'éclaire pas.
    world.spawn((Light::directional(Vec3::new(0.5, 0.65, 1.0), 0.12), Transform::default().with_rotation(Quat::from_rotation_y(0.6) * Quat::from_rotation_x(-FRAC_PI_4))));
}

impl GameState for Wall {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::KeyR) {
            self.toggle_relief();
        }
        if frame.input.is_key_pressed(KeyCode::KeyP) {
            let mut paused = self.scene.world_mut().resource_mut::<Paused>();
            paused.0 = !paused.0;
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
        view.ambient_light = Vec3::splat(0.015);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("R", "couper ou remettre le relief"), ("P", "arrêter ou relancer la lampe")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : normal maps".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Wall::new(assets)?), |context| Ok(Box::new(ReliefRenderer::new(context, updates)?))).run()?;
    Ok(())
}
