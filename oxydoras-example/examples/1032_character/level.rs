use std::f32::consts::FRAC_PI_4;
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::{InputView, KeyCode};
use oxydoras_core::rendering::asset::{Assets, Material};
use oxydoras_core::rendering::debug::CommandReader;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{AnimationPlayer, Appearance, Camera, Cameras, Light, Model, RenderMatrix, Scene, SceneView, SimulationStep, Transform};

use crate::panels::{GuiFocus, LevelCommand};

const WALKER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1032_character/walker.glb");

/// En mètres par seconde : la distance que parcourent les pieds dans « walk » et dans « run ». À une autre vitesse, ils glisseraient sur le sol.
const WALKING_SPEED: f32 = 0.92;
const RUNNING_SPEED: f32 = 2.87;
/// Plus grand, le personnage se tourne plus vite.
const TURNING_SPEED: f32 = 10.0;
/// La caméra, par rapport au personnage.
const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 2.2, 4.5);
const FADES: [f32; 3] = [AnimationPlayer::DEFAULT_FADE, 0.0, 1.0];

/// Sur la racine du personnage, avec son `AnimationPlayer` : ce que le joueur lui demande.
#[derive(Component, Default)]
pub struct Character {
    /// De longueur 1, ou nulle à l'arrêt.
    pub direction: Vec3,
    pub running: bool,
    /// Remis à `false` dès que le geste commence.
    pub greets: bool,
}

/// Avance dans la direction demandée, et se tourne peu à peu vers elle.
fn walk(step: Res<SimulationStep>, mut characters: Query<(&Character, &mut Transform)>) {
    let step = step.0.as_secs_f32();
    for (character, mut transform) in &mut characters {
        if character.direction == Vec3::ZERO {
            continue;
        }
        let speed = if character.running { RUNNING_SPEED } else { WALKING_SPEED };
        transform.translation += character.direction * speed * step;
        // Le modèle regarde vers +Z.
        let facing = Quat::from_rotation_y(character.direction.x.atan2(character.direction.z));
        transform.rotation = transform.rotation.slerp(facing, (TURNING_SPEED * step).min(1.0));
    }
}

/// Choisit l'animation d'après ce que fait le personnage. Le fondu se fait tout seul.
fn animate(mut characters: Query<(&mut Character, &mut AnimationPlayer)>) {
    for (mut character, mut player) in &mut characters {
        let greets = std::mem::take(&mut character.greets);
        if character.direction != Vec3::ZERO {
            player.play(if character.running { "run" } else { "walk" });
        } else if greets {
            player.play_once("wave");
        } else if player.name() != "wave" || player.is_finished() {
            player.play("idle");
        }
    }
}

pub struct Level {
    scene: Scene,
    character: Entity,
    commands: CommandReader<LevelCommand>,
    gui_focus: GuiFocus,
    inspector_open: bool,
    /// Une place dans `FADES`.
    fade: usize,
}

impl Level {
    pub fn new(assets: &Assets, commands: CommandReader<LevelCommand>) -> Self {
        let mut scene = Scene::new();
        // `animate` choisit ce qui sera joué au pas suivant.
        scene.add_systems((walk, animate).chain());
        let world = scene.world_mut();
        let model = Model::declare_file(WALKER, assets);
        let character = model.spawn(world);
        world.entity_mut(character).insert((Name::new("hero"), Character::default(), AnimationPlayer::new("idle")));
        // Il n'a pas de `Character` : aucun système ne choisit son animation, donc l'inspecteur peut en changer.
        let spectator = model.spawn(world);
        world.entity_mut(spectator).insert((Name::new("spectator"), AnimationPlayer::new("wave"), Transform::from_translation(Vec3::new(1.6, 0.0, -1.5))));
        furnish(world, assets);
        Self { scene, character, commands, gui_focus: GuiFocus::default(), inspector_open: false, fade: 0 }
    }

    pub fn character(&mut self) -> Mut<'_, Character> {
        self.scene.world_mut().get_mut(self.character).expect("le personnage n'est jamais détruit")
    }

    pub fn set_fade(&mut self, fade: f32) {
        if let Some(mut player) = self.scene.world_mut().get_mut::<AnimationPlayer>(self.character) {
            player.fade = fade;
        }
    }
}

/// La direction demandée au clavier, vue par la caméra : en haut, c'est vers -Z.
fn direction(input: &InputView) -> Vec3 {
    let axis = |negative: [KeyCode; 2], positive: [KeyCode; 2]| {
        let is_down = |keys: [KeyCode; 2]| f32::from(u8::from(keys.into_iter().any(|key| input.is_key_down(key))));
        is_down(positive) - is_down(negative)
    };
    // Les noms sont ceux d'un clavier QWERTY : ces touches sont ZQSD sur un AZERTY.
    let x = axis([KeyCode::KeyA, KeyCode::ArrowLeft], [KeyCode::KeyD, KeyCode::ArrowRight]);
    let z = axis([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]);
    Vec3::new(x, 0.0, z).normalize_or_zero()
}

/// Un sol et des piliers, pour voir que l'on avance.
fn furnish(world: &mut World, assets: &Assets) {
    let cube = assets.meshes.shape(Shape::Cube);
    let floor = assets.materials.add(Material { base_color: Vec3::splat(0.2), roughness: 0.8, ..Default::default() });
    world.spawn((Name::new("floor"), Appearance::new(cube, floor), Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(60.0, 0.2, 60.0))));
    let [stone, line] = [Vec3::new(0.45, 0.5, 0.6), Vec3::splat(0.32)].map(|color| assets.materials.add(Material { base_color: color, roughness: 0.7, ..Default::default() }));
    let pillars = world.spawn((Name::new("pillars"), Transform::default())).id();
    for index in 0..30 {
        let at = index as f32 * 2.0 - 29.0;
        // Un quadrillage de 2 m, à peine au-dessus du sol.
        for (place, size) in [(Vec3::new(at, 0.0, 0.0), Vec3::new(0.03, 0.004, 60.0)), (Vec3::new(0.0, 0.0, at), Vec3::new(60.0, 0.004, 0.03))] {
            world.spawn((Appearance::new(cube, line), Transform::from_translation(place).with_scale(size), ChildOf(pillars)));
        }
        if index % 2 == 0 {
            for side in [-4.0, 4.0] {
                world.spawn((Appearance::new(cube, stone), Transform::from_translation(Vec3::new(side, 1.0, at)).with_scale(Vec3::new(0.4, 2.0, 0.4)), ChildOf(pillars)));
            }
        }
    }
    world.spawn((Name::new("sun"), Light::directional(Vec3::new(1.0, 0.96, 0.9), 2.2), Transform::default().with_rotation(Quat::from_rotation_y(0.6) * Quat::from_rotation_x(-FRAC_PI_4))));
    world.spawn((Name::new("sky"), Light::directional(Vec3::new(0.5, 0.65, 1.0), 0.8), Transform::default().with_rotation(Quat::from_rotation_y(-2.2) * Quat::from_rotation_x(-0.5))));
}

impl GameState for Level {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        for command in self.commands.read() {
            match command {
                LevelCommand::EditScene(edit) => self.scene.apply(edit),
                LevelCommand::SetGuiFocus(focus) => self.gui_focus = focus,
            }
        }
        if frame.input.is_key_pressed(KeyCode::F2) {
            self.inspector_open = !self.inspector_open;
        }
        // Un nombre tapé dans l'inspecteur ne doit pas faire marcher le personnage.
        if self.gui_focus.keyboard {
            self.character().direction = Vec3::ZERO;
            return Ok(());
        }
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::KeyF) {
            self.fade = (self.fade + 1) % FADES.len();
            self.set_fade(FADES[self.fade]);
            println!("Fondu : {} s", FADES[self.fade]);
        }
        let mut character = self.character();
        character.direction = direction(&frame.input);
        character.running = frame.input.is_key_down(KeyCode::ShiftLeft) || frame.input.is_key_down(KeyCode::ShiftRight);
        character.greets |= frame.input.is_key_pressed(KeyCode::KeyE);
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        self.scene.build_view(interpolation, view);
        // Après la scène : elle vient de calculer où le personnage est affiché.
        let position = self.scene.world().get::<RenderMatrix>(self.character).map_or(Vec3::ZERO, |matrix| matrix.world_from_entity().w_axis.truncate());
        let mut camera = Camera::new(position + CAMERA_OFFSET);
        camera.look_at(position + Vec3::Y * 0.9);
        view.cameras = Cameras::new(camera);
        view.ambient_light = Vec3::splat(0.2);
        if self.inspector_open {
            self.scene.list_entities(view);
        }
        Ok(())
    }
}
