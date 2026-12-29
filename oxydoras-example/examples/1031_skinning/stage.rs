use std::f32::consts::FRAC_PI_4;
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, Handle, Material, Transparency};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{AnimationPlayer, Appearance, Camera, Cameras, FreeCameraController, Hidden, Light, Model, ModelFile, Scene, SceneView, Skeleton, SpawnedScene, Transform};

/// Quel que soit le modèle, son plus grand côté fait cette taille, en mètres.
const SIZE: f32 = 1.7;
const CROWD_ROWS: usize = 10;
const SPACING: f32 = 1.4;
/// L'os qui tient la lampe, dans `walker.glb`.
const HAND: &str = "left hand";
const ANIMATION_KEYS: [KeyCode; 9] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];

/// Sur la racine d'un personnage, avec son `AnimationPlayer`. Contient son rang.
#[derive(Component)]
struct Character(usize);

/// Sur ce qui montre un os : une boule à l'articulation, ou une barre jusqu'à l'os suivant.
#[derive(Component)]
struct BoneMarker;

/// Le matériau d'un morceau de peau, pour le lui rendre quand on ne regarde plus les os.
#[derive(Component)]
struct Skinned(Handle<Material>);

pub struct Stage {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    /// Un peu de peau reste visible autour des os.
    ghost: Handle<Material>,
    animations: Vec<String>,
    show_bones: bool,
    crowd: bool,
}

impl Stage {
    pub fn new(path: &str, assets: Assets) -> Result<Self, CoreError> {
        // La taille et les animations servent tout de suite : le fichier est donc lu ici, sans passer par le thread de chargement.
        let file = ModelFile::load(path)?;
        let (min, max) = file.bounds().unwrap_or((Vec3::ZERO, Vec3::ONE));
        let animations: Vec<_> = file.animations().iter().map(|animation| animation.name().to_string()).collect();
        println!("Animations : {}", if animations.is_empty() { "aucune".to_string() } else { animations.join(", ") });
        let model = file.upload(&assets)?;

        let scale = SIZE / (max - min).max_element().max(f32::EPSILON);
        let feet = Vec3::new((min.x + max.x) / 2.0, min.y, (min.z + max.z) / 2.0);
        let mut scene = Scene::new();
        let world = scene.world_mut();
        for rank in 0..CROWD_ROWS * CROWD_ROWS {
            spawn_character(world, &assets, &model, rank, Transform::from_translation(place(rank) - feet * scale).with_scale(Vec3::splat(scale)), scale);
        }
        furnish(world, &assets);

        let mut camera = Camera::new(Vec3::new(0.9, 1.3, 2.7));
        camera.look_at(Vec3::Y * 0.85);
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        let ghost = assets.materials.add(Material {
            base_color: Vec3::new(0.5, 0.7, 1.0),
            transparency: Transparency::Blended { opacity: 0.25 },
            ..Default::default()
        });
        let mut stage = Self { scene, cameras, controller, ghost, animations, show_bones: false, crowd: false };
        stage.show_the_right_entities();
        stage.play(1);
        Ok(stage)
    }

    /// Joue une animation, choisie par sa place dans le fichier. Sans effet s'il n'y en a pas autant.
    pub fn play(&mut self, index: usize) {
        let Some(name) = self.animations.get(index).or(self.animations.first()) else { return };
        let world = self.scene.world_mut();
        for (mut player, character) in world.query::<(&mut AnimationPlayer, &Character)>().iter_mut(world) {
            player.play(name);
            // Chacun commence à un instant différent, sinon la foule bougerait d'un bloc.
            player.seek(character.0 as f32 * 0.37);
        }
    }

    /// Règle la vitesse ou la pause de tous les personnages.
    fn change(&mut self, change: impl Fn(&mut AnimationPlayer)) {
        let world = self.scene.world_mut();
        world.query::<&mut AnimationPlayer>().iter_mut(world).for_each(|mut player| change(&mut player));
    }

    pub fn toggle_bones(&mut self) {
        self.show_bones = !self.show_bones;
        let world = self.scene.world_mut();
        for (mut appearance, skin) in world.query::<(&mut Appearance, &Skinned)>().iter_mut(world) {
            appearance.material = if self.show_bones { self.ghost } else { skin.0 };
        }
        self.show_the_right_entities();
    }

    pub fn toggle_crowd(&mut self) {
        self.crowd = !self.crowd;
        self.show_the_right_entities();
    }

    /// `Hidden` cache une entité et ses enfants. Un os caché déforme quand même la peau : c'est sa place qui compte.
    fn show_the_right_entities(&mut self) {
        let world = self.scene.world_mut();
        let characters: Vec<_> = world.query::<(Entity, &Character)>().iter(world).map(|(entity, character)| (entity, self.crowd || character.0 == 0)).collect();
        let markers: Vec<_> = world.query_filtered::<Entity, With<BoneMarker>>().iter(world).map(|entity| (entity, self.show_bones)).collect();
        for (entity, visible) in characters.into_iter().chain(markers) {
            if visible {
                world.entity_mut(entity).remove::<Hidden>();
            } else {
                world.entity_mut(entity).insert(Hidden);
            }
        }
    }
}

/// Le premier est au centre. Les autres forment un carré derrière lui.
fn place(rank: usize) -> Vec3 {
    let (row, column) = (rank / CROWD_ROWS, rank % CROWD_ROWS);
    // 0, 1, -1, 2, -2...
    let side = if column.is_multiple_of(2) { -((column / 2) as f32) } else { column.div_ceil(2) as f32 };
    Vec3::new(side, 0.0, -(row as f32)) * SPACING
}

fn spawn_character(world: &mut World, assets: &Assets, model: &Model, rank: usize, transform: Transform, scale: f32) {
    let root = model.spawn(world);
    world.entity_mut(root).insert((Character(rank), AnimationPlayer::new(""), transform));

    // Chaque matériau du modèle fait un morceau de peau, sur sa propre entité. Tous partagent le même squelette.
    let skins: Vec<_> =
        world.query::<(Entity, &Appearance, &Skeleton)>().iter(world).filter(|(entity, ..)| !world.entity(*entity).contains::<Skinned>()).map(|(entity, appearance, skeleton)| (entity, appearance.material, skeleton.clone())).collect();
    for (entity, material, _) in &skins {
        world.entity_mut(*entity).insert(Skinned(*material));
    }
    if let Some((_, _, skeleton)) = skins.first() {
        show_joints(world, assets, skeleton, scale);
    }

    // Une lampe dans la main du premier. L'os est une entité : l'objet le suit, comme n'importe quel enfant.
    let hand = world.get::<SpawnedScene>(root).and_then(|scene| scene.entity(HAND).ok());
    if let (0, Some(hand)) = (rank, hand) {
        let color = Vec3::new(1.0, 0.75, 0.35);
        let lit = assets.materials.add(Material { emissive: color * 6.0, ..Material::color(color) });
        world.spawn((Appearance::new(assets.meshes.shape(Shape::Sphere), lit), Light::point(color, 0.8, 4.0), Transform::from_translation(Vec3::new(0.05, -0.12, 0.04)).with_scale(Vec3::splat(0.13)), ChildOf(hand)));
    }
}

/// Une boule par articulation, et une barre entre deux os qui se suivent. Ce sont les enfants des os : rien d'autre à faire pour qu'ils bougent.
fn show_joints(world: &mut World, assets: &Assets, skeleton: &Skeleton, scale: f32) {
    let ball = Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::new(1.0, 0.45, 0.05)));
    let bar = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::splat(0.85)));
    let joints: Vec<_> = skeleton.joints().iter().map(|joint| joint.entity).collect();
    for &joint in &joints {
        world.spawn((ball, BoneMarker, Transform::default().with_scale(Vec3::splat(0.045 / scale)), ChildOf(joint)));
        let Some(parent) = world.get::<ChildOf>(joint).map(ChildOf::parent).filter(|parent| joints.contains(parent)) else {
            continue;
        };
        let Some(end) = world.get::<Transform>(joint).map(|transform| transform.translation) else { continue };
        let Some(direction) = end.try_normalize() else { continue };
        let width = 0.018 / scale;
        let place = Transform::from_translation(end / 2.0).with_rotation(Quat::from_rotation_arc(Vec3::Y, direction)).with_scale(Vec3::new(width, end.length(), width));
        world.spawn((bar, BoneMarker, place, ChildOf(parent)));
    }
}

fn furnish(world: &mut World, assets: &Assets) {
    let floor = assets.materials.add(Material { base_color: Vec3::splat(0.25), roughness: 0.8, ..Default::default() });
    world.spawn((Appearance::new(assets.meshes.shape(Shape::Cube), floor), Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(40.0, 0.2, 40.0))));
    world.spawn((Light::directional(Vec3::new(1.0, 0.96, 0.9), 2.2), Transform::default().with_rotation(Quat::from_rotation_y(0.6) * Quat::from_rotation_x(-FRAC_PI_4))));
    world.spawn((Light::directional(Vec3::new(0.5, 0.65, 1.0), 0.8), Transform::default().with_rotation(Quat::from_rotation_y(-2.2) * Quat::from_rotation_x(-0.5))));
}

impl GameState for Stage {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        for (index, key) in ANIMATION_KEYS.into_iter().enumerate() {
            if frame.input.is_key_pressed(key) && index < self.animations.len() {
                self.play(index);
            }
        }
        if frame.input.is_key_pressed(KeyCode::KeyO) {
            self.toggle_bones();
        }
        if frame.input.is_key_pressed(KeyCode::KeyC) {
            self.toggle_crowd();
        }
        if frame.input.is_key_pressed(KeyCode::KeyV) {
            self.change(|player| player.speed = if player.speed == 1.0 { 0.2 } else { 1.0 });
        }
        if frame.input.is_key_pressed(KeyCode::KeyP) {
            self.change(|player| player.paused = !player.paused);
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
        view.ambient_light = Vec3::splat(0.2);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
