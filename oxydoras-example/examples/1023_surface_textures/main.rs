//! Une plaque de métal peinte, usée et lumineuse, avec un seul matériau : `cargo run -p oxydoras-example --example 1023_surface_textures`
//!
//! - T pour couper la texture de surface, et la remettre : sans elle, l'acier nu redevient du plastique gris ;
//! - O pour couper seulement l'occlusion : les rainures perdent leur ombre ;
//! - L pour éteindre les petites lampes du mur, et les rallumer ;
//! - P pour arrêter la lampe qui bouge, et la relancer ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Un seul `Material` couvre le mur. Ses textures changent ses nombres à chaque pixel :
//! 1. `surface_texture` contient l'occlusion dans le rouge, la rugosité dans le vert et le métal dans le bleu ;
//! 2. `emissive_texture` dit où il brille. Ces lampes n'éclairent pas le reste : il faudrait une `Light` ;
//! 3. dans le shader, `read_surface`, de `material.glsl`, lit tout le matériau, et `reflected_light`, de `lighting.glsl`, l'éclaire.
//!
//! Pour voir l'occlusion, regarde une rainure loin de la lampe : elle n'assombrit que la lumière ambiante.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod plates;
// Le `Renderer` de l'exemple 1021 lit déjà tout le matériau : il convient tel quel.
#[path = "../1021_normal_maps/relief_pass.rs"]
mod relief_pass;
#[path = "../1021_normal_maps/renderer.rs"]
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
use oxydoras_core::rendering::asset::{Assets, Handle, Material, Texture};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Light, Scene, SceneView, SimulationStep, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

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
    plates: Handle<Material>,
    /// Avec toutes ses textures.
    description: Material,
    /// La même texture de surface, sans l'occlusion.
    without_occlusion: Handle<Texture>,
    shows: Shows,
    cameras: Cameras,
    controller: FreeCameraController,
}

/// Ce que les touches coupent.
struct Shows {
    surface: bool,
    occlusion: bool,
    lamps: bool,
}

impl Wall {
    fn new(assets: Assets) -> Result<Self, CoreError> {
        let description = Material {
            base_color_texture: Some(assets.textures.add(plates::color())?),
            normal_map: Some(assets.textures.add(plates::relief())?),
            surface_texture: Some(assets.textures.add(plates::surface(true))?),
            // La texture les multiplie : à 1, elle décide seule.
            metallic: 1.0,
            roughness: 1.0,
            emissive: Vec3::new(1.0, 0.45, 0.1) * 4.0,
            emissive_texture: Some(assets.textures.add(plates::glow())?),
            ..Default::default()
        };
        let without_occlusion = assets.textures.add(plates::surface(false))?;
        let plates = assets.materials.add(description);

        let mut scene = Scene::new();
        // `chain` : les deux systèmes modifient des `Transform`, il faut donc choisir l'ordre.
        scene.add_systems((move_lamps, spin).chain());
        spawn(&mut scene, &assets, plates);

        let mut camera = Camera::new(Vec3::new(1.0, 1.9, 5.6));
        camera.look_at(Vec3::new(0.3, 1.6, 0.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        let shows = Shows { surface: true, occlusion: true, lamps: true };
        Ok(Self { scene, assets, plates, description, without_occlusion, shows, cameras, controller })
    }

    fn update_material(&self) {
        let mut material = self.description;
        if !self.shows.occlusion {
            material.surface_texture = Some(self.without_occlusion);
        }
        if !self.shows.surface {
            let Material { metallic, roughness, .. } = Material::default();
            material = Material { surface_texture: None, metallic, roughness, ..material };
        }
        if !self.shows.lamps {
            material.emissive = Vec3::ZERO;
        }
        self.assets.materials.set(self.plates, material);
    }
}

fn spawn(scene: &mut Scene, assets: &Assets, plates: Handle<Material>) {
    let [square, cube, sphere] = [Shape::Square, Shape::Cube, Shape::Sphere].map(|shape| assets.meshes.shape(shape));
    let world = scene.world_mut();
    world.insert_resource(Paused(false));

    world.spawn((Appearance::new(square, plates), Transform::from_translation(Vec3::Y * 2.0).with_scale(Vec3::new(8.0, 4.0, 1.0))));
    // Sur une boule, la droite de la texture change de direction partout : c'est là que servent les tangentes.
    world.spawn((Appearance::new(sphere, plates), Transform::from_translation(Vec3::new(2.4, 0.9, 1.1)).with_scale(Vec3::splat(1.8)), Spin(0.3)));
    let floor = assets.materials.add(Material { base_color: Vec3::splat(0.25), roughness: 0.8, ..Default::default() });
    world.spawn((Appearance::new(cube, floor), Transform::from_translation(Vec3::new(0.0, -0.1, 3.0)).with_scale(Vec3::new(12.0, 0.2, 8.0))));

    let color = Vec3::new(1.0, 0.8, 0.55);
    let glow = assets.materials.add(Material { base_color: Vec3::ZERO, emissive: color * 8.0, ..Default::default() });
    world.spawn((Appearance::new(sphere, glow), Transform::from_translation(lamp_position(0.0)).with_scale(Vec3::splat(0.12)), Light::point(color, 7.0, 12.0), Lamp(0.0)));
    // La lune, pour voir ce que la lampe n'éclaire pas.
    world.spawn((Light::directional(Vec3::new(0.5, 0.65, 1.0), 0.8), Transform::default().with_rotation(Quat::from_rotation_y(0.6) * Quat::from_rotation_x(-FRAC_PI_4))));
}

impl GameState for Wall {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        let mut changed = false;
        for (key, shown) in [(KeyCode::KeyT, &mut self.shows.surface), (KeyCode::KeyO, &mut self.shows.occlusion), (KeyCode::KeyL, &mut self.shows.lamps)] {
            if frame.input.is_key_pressed(key) {
                *shown = !*shown;
                changed = true;
            }
        }
        if changed {
            self.update_material();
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
        view.ambient_light = Vec3::splat(0.35);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("T", "couper ou remettre la texture de surface"), ("O", "couper ou remettre l'occlusion"), ("L", "éteindre ou rallumer les lampes du mur"), ("P", "arrêter ou relancer la lampe qui bouge")], FREE_CAMERA, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : textures de surface".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Wall::new(assets)?), |context| Ok(Box::new(ReliefRenderer::new(context, updates)?))).run()?;
    Ok(())
}
