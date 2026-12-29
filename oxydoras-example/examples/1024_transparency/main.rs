//! Du verre, une découpe, des feuilles à deux faces et un objet en miroir : `cargo run -p oxydoras-example --example 1024_transparency`
//!
//! - V pour rendre les vitres opaques, et de nouveau transparentes ;
//! - F pour ne montrer qu'une face des feuilles et des vitres, puis les deux ;
//! - P pour arrêter le manège, et le relancer ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Quatre cas, et ce que chacun demande :
//! 1. le grillage et les plantes sont découpés (`Transparency::Cutout`) : le shader jette leurs pixels vides, et rien d'autre ne change ;
//! 2. les vitres se mélangent à ce qui est derrière (`Transparency::Blended`) : `SortedObjects` les dessine en dernier, de la plus loin à la plus
//!    proche. Regarde le manège tourner : leur ordre change sans cesse ;
//! 3. les feuilles se voient des deux côtés (`Material::double_sided`), et chaque face est éclairée du sien ;
//! 4. le F de droite est celui de gauche, avec une échelle de -1 en largeur. Sans rien faire, on en verrait l'intérieur.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;
mod scene_pass;

use std::f32::consts::{FRAC_PI_4, PI, TAU};
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, Handle, Material, Texture, Transparency};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Light, Scene, SceneView, SimulationStep, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::SceneRenderer;

/// Tourne sur lui-même, en radians par seconde.
#[derive(Component)]
struct Spin(f32);

/// Le manège s'arrête quand il vaut `true`.
#[derive(Resource)]
struct Paused(bool);

fn spin(step: Res<SimulationStep>, paused: Res<Paused>, mut spinning: Query<(&Spin, &mut Transform)>) {
    if paused.0 {
        return;
    }
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

/// Des fils croisés, séparés par des trous d'opacité nulle.
fn fence() -> Texture {
    Texture::from_fn(256, 256, |x, y| {
        // En diagonale, avec un motif qui se répète d'un bord à l'autre.
        let is_wire = (x + y) % 64 < 9 || (x + 256 - y) % 64 < 9;
        [170, 175, 180, if is_wire { 255 } else { 0 }]
    })
}

/// Une plante : une tige, et des feuilles en forme d'amande, de plus en plus petites vers le haut.
fn plant() -> Texture {
    const SIZE: f32 = 256.0;
    Texture::from_fn(SIZE as u32, SIZE as u32, |x, y| {
        let (across, height) = ((x as f32 + 0.5) / SIZE * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / SIZE);
        let is_leaf = (0..6).any(|leaf| {
            let base = 0.08 + leaf as f32 * 0.14;
            let length = 0.95 - leaf as f32 * 0.13;
            let along = across.abs() / length;
            // Elle monte en s'écartant de la tige.
            along < 1.0 && (height - base - 0.16 * along).abs() < 0.06 * (along * PI).sin()
        });
        let is_stem = across.abs() < 0.025 && height < 0.93;
        // Les pixels vides gardent la couleur des autres : les mipmaps mélangent les deux, et du noir ferait un contour sombre.
        [60, (110.0 + 80.0 * height) as u8, 40, if is_leaf || is_stem { 255 } else { 0 }]
    })
}

struct Greenhouse {
    scene: Scene,
    assets: Assets,
    /// Avec leur description de départ, que les touches modifient.
    panes: Vec<(Handle<Material>, Material)>,
    leaves: (Handle<Material>, Material),
    is_glass: bool,
    has_two_faces: bool,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Greenhouse {
    fn new(assets: Assets) -> Result<Self, CoreError> {
        let add = |description: Material| (assets.materials.add(description), description);
        let colors = [Vec3::new(1.0, 0.15, 0.1), Vec3::new(1.0, 0.75, 0.1), Vec3::new(0.1, 0.8, 0.3), Vec3::new(0.1, 0.4, 1.0), Vec3::new(0.7, 0.2, 1.0)];
        let panes: Vec<_> = colors
            .map(|base_color| {
                add(Material {
                    base_color,
                    roughness: 0.2,
                    transparency: Transparency::Blended { opacity: 0.45 },
                    double_sided: true,
                    ..Default::default()
                })
            })
            .into();
        let cutout = |texture| Material { transparency: Transparency::Cutout { threshold: 0.5 }, double_sided: true, ..Material::textured(texture) };
        let leaves = add(Material { roughness: 0.6, ..cutout(assets.textures.add(plant())?) });
        let wires = assets.materials.add(Material { metallic: 0.6, ..cutout(assets.textures.add(fence())?) });

        let mut scene = Scene::new();
        scene.add_systems(spin);
        spawn(&mut scene, &assets, &panes, leaves.0, wires);

        let mut camera = Camera::new(Vec3::new(0.5, 1.9, 4.9));
        camera.look_at(Vec3::new(0.0, 1.1, 0.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Ok(Self { scene, assets, panes, leaves, is_glass: true, has_two_faces: true, cameras, controller })
    }

    fn update_materials(&self) {
        for (pane, description) in &self.panes {
            let transparency = if self.is_glass { description.transparency } else { Transparency::Opaque };
            self.assets.materials.set(*pane, Material { transparency, double_sided: self.has_two_faces, ..*description });
        }
        let (leaves, description) = self.leaves;
        self.assets.materials.set(leaves, Material { double_sided: self.has_two_faces, ..description });
    }
}

fn spawn(scene: &mut Scene, assets: &Assets, panes: &[(Handle<Material>, Material)], leaves: Handle<Material>, wires: Handle<Material>) {
    let [square, cube, sphere] = [Shape::Square, Shape::Cube, Shape::Sphere].map(|shape| assets.meshes.shape(shape));
    let world = scene.world_mut();
    world.insert_resource(Paused(false));
    let mut place = |mesh, material, position, rotation, scale| world.spawn((Appearance::new(mesh, material), Transform::from_translation(position).with_rotation(rotation).with_scale(scale))).id();

    let floor = assets.materials.add(Material { base_color: Vec3::splat(0.25), roughness: 0.8, ..Default::default() });
    place(cube, floor, Vec3::new(0.0, -0.1, 0.0), Quat::IDENTITY, Vec3::new(14.0, 0.2, 10.0));
    // Le grillage est derrière : on voit à travers, et une boule passe entre les deux.
    for x in -2..=2 {
        place(square, wires, Vec3::new(x as f32 * 2.0, 1.0, -2.6), Quat::IDENTITY, Vec3::splat(2.0));
    }
    let clay = assets.materials.add(Material { base_color: Vec3::new(0.8, 0.35, 0.2), roughness: 0.7, ..Default::default() });
    place(sphere, clay, Vec3::new(1.6, 0.7, -3.8), Quat::IDENTITY, Vec3::splat(1.4));
    // Chaque plante est faite de trois carrés qui se croisent. Découpés, ils n'ont pas besoin d'être triés.
    for x in [-2.6, 2.6] {
        for turn in 0..3 {
            place(square, leaves, Vec3::new(x, 0.7, 1.4), Quat::from_rotation_y(turn as f32 * PI / 3.0), Vec3::splat(1.4));
        }
    }

    // Le même F deux fois. Un parent en miroir y met tous ses enfants.
    for (x, width) in [(-3.4, 1.0), (3.4, -1.0)] {
        let letter = world.spawn(Transform::from_translation(Vec3::new(x, 0.0, -1.0)).with_scale(Vec3::new(width, 1.0, 1.0))).id();
        for (position, scale) in [(Vec3::new(-0.3, 0.9, 0.0), Vec3::new(0.3, 1.8, 0.3)), (Vec3::new(0.2, 1.65, 0.0), Vec3::new(0.7, 0.3, 0.3)), (Vec3::new(0.1, 1.0, 0.0), Vec3::new(0.5, 0.3, 0.3))] {
            world.spawn((Appearance::new(cube, clay), Transform::from_translation(position).with_scale(scale), ChildOf(letter)));
        }
    }

    // Les vitres sont autour d'un axe, comme sur un manège, et une boule est au milieu.
    let carousel = world.spawn((Transform::default(), Spin(0.5))).id();
    let white = assets.materials.add(Material { base_color: Vec3::splat(0.8), roughness: 0.4, ..Default::default() });
    world.spawn((Appearance::new(sphere, white), Transform::from_translation(Vec3::Y).with_scale(Vec3::splat(0.7))));
    for (index, (pane, _)) in panes.iter().enumerate() {
        let turn = Quat::from_rotation_y(index as f32 * TAU / panes.len() as f32);
        let position = turn * Vec3::Z * 1.2 + Vec3::Y * 1.1;
        world.spawn((Appearance::new(square, *pane), Transform::from_translation(position).with_rotation(turn).with_scale(Vec3::new(1.1, 1.8, 1.0)), ChildOf(carousel)));
    }

    world.spawn((Light::point(Vec3::new(1.0, 0.85, 0.65), 14.0, 15.0), Transform::from_translation(Vec3::new(2.5, 3.2, 3.0))));
    world.spawn((Light::directional(Vec3::new(0.8, 0.9, 1.0), 1.0), Transform::default().with_rotation(Quat::from_rotation_y(-0.5) * Quat::from_rotation_x(-FRAC_PI_4))));
}

impl GameState for Greenhouse {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        let mut changed = false;
        for (key, enabled) in [(KeyCode::KeyV, &mut self.is_glass), (KeyCode::KeyF, &mut self.has_two_faces)] {
            if frame.input.is_key_pressed(key) {
                *enabled = !*enabled;
                changed = true;
            }
        }
        if changed {
            self.update_materials();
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
        view.ambient_light = Vec3::splat(0.25);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("V", "rendre les vitres opaques ou transparentes"), ("F", "montrer une ou deux faces"), ("P", "arrêter ou relancer le manège")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : transparence".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Greenhouse::new(assets)?), |context| Ok(Box::new(SceneRenderer::new(context, updates)?))).run()?;
    Ok(())
}
