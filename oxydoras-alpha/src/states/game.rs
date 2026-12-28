use std::rc::Rc;
use std::time::Duration;

use bevy_ecs::prelude::IntoScheduleConfigs;
use bevy_ecs::query::With;
use oxydoras_core::audio::{Audio, Music, Sound};
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::ValueSender;
use oxydoras_core::error::GameError;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, Scene, SceneView, Transform};

use crate::states::game_ecs::{
    BALL_INITIAL_POS, BALL_INITIAL_SPEED, BALL_RADIUS, BRICK_COUNT_X, BRICK_COUNT_Y, BRICK_GAP, BRICK_HEIGHT, BRICK_WIDTH, Ball, Brick, FIELD_DEPTH, FIELD_HEIGHT, FIELD_WIDTH, GameEvent, GameEvents, LIVE_INITIAL_VALUE, Lives, MUSIC_FADE,
    MUSIC_LOW_VOLUME, MUSIC_VOLUME, PADDLE_HEIGHT, PADDLE_WIDTH, Paddle, PaddleInput, Score, Velocity, WALL_WIDTH, bounce_on_bricks, bounce_on_paddle, bounce_on_walls, move_ball, move_paddle, respawn_lost_ball,
};
use crate::states::game_over::GameOver;
use crate::states::pause::Pause;

/// La distance de la caméra au plan du jeu. À 15 m, on voit environ 17 m de haut et, dans une fenêtre en 16/9, 30 m de large.
const CAMERA_DISTANCE: f32 = 15.0;

/// Le morceau de la partie. Il est relu dès qu'on l'enregistre, sans fermer le jeu.
const SONG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/res/music/song.strudel");
/// Les bruitages, calculés au début de la partie.
const SOUND_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/res/sounds");

pub struct Sounds {
    paddle: Sound,
    wall: Sound,
    brick: Sound,
    lost: Sound,
    win: Sound,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Playing,
    Paused,
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hud {
    pub score: u32,
    pub lives: u32,
    pub status: Status,
}

/// La partie en cours.
///
/// Le jeu se joue dans le plan Z = 0, face à la caméra : X va vers la droite, Y vers le haut, et le centre de l'écran est à l'origine.
pub struct Game {
    scene: Scene,
    cameras: Cameras,
    assets: Assets,
    hud: ValueSender<Hud>,
    audio: Rc<Audio>,
    music: Option<Music>,
    sounds: Option<Sounds>,
    /// Le temps pendant lequel la musique reste basse, en secondes.
    music_low_time: f32,
}

impl Game {
    pub fn new(assets: Assets, hud: ValueSender<Hud>, audio: Rc<Audio>) -> Self {
        let mut scene = Scene::new();

        insert_resources(&mut scene);
        insert_systems(&mut scene);
        spawn_paddle(&mut scene, &assets);
        spawn_ball(&mut scene, &assets);
        spawn_walls(&mut scene, &assets);
        spawn_bricks(&mut scene, &assets);

        // Sans rotation, une caméra regarde vers -Z : droit sur le plan du jeu.
        let cameras = Cameras::new(Camera::new(Vec3::Z * CAMERA_DISTANCE));
        Self { scene, cameras, hud, assets, audio, music: None, sounds: None, music_low_time: 0.0 }
    }
}

fn insert_resources(scene: &mut Scene) {
    scene.world_mut().insert_resource(PaddleInput(0.0));
    scene.world_mut().insert_resource(Score(0));
    scene.world_mut().insert_resource(Lives(LIVE_INITIAL_VALUE));
    scene.world_mut().insert_resource(GameEvents(Vec::new()));
}

fn insert_systems(scene: &mut Scene) {
    scene.add_systems((move_paddle, move_ball, bounce_on_walls, bounce_on_paddle, bounce_on_bricks, respawn_lost_ball).chain());
}

fn spawn_paddle(scene: &mut Scene, assets: &Assets) {
    let paddle = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(1.0, 0.0, 0.0)));

    scene.world_mut().spawn((Paddle, paddle, Transform::from_translation(Vec3::new(0.0, -7.0, 0.0)).with_scale(Vec3::new(PADDLE_WIDTH, PADDLE_HEIGHT, FIELD_DEPTH))));
}

fn spawn_ball(scene: &mut Scene, assets: &Assets) {
    let ball = Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::new(1.0, 1.0, 0.0)));
    scene.world_mut().spawn((Ball, ball, Transform::from_translation(BALL_INITIAL_POS).with_scale(Vec3::splat(2.0 * BALL_RADIUS)), Velocity(BALL_INITIAL_SPEED)));
}

fn spawn_walls(scene: &mut Scene, assets: &Assets) {
    let wall = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(1.0, 1.0, 1.0)));
    scene.world_mut().spawn((wall, Transform::from_translation(Vec3::new(-FIELD_WIDTH / 2.0 - WALL_WIDTH / 2.0, 0.0, 0.0)).with_scale(Vec3::new(WALL_WIDTH, FIELD_HEIGHT + 2.0, FIELD_DEPTH))));
    scene.world_mut().spawn((wall, Transform::from_translation(Vec3::new(FIELD_WIDTH / 2.0 + WALL_WIDTH / 2.0, 0.0, 0.0)).with_scale(Vec3::new(WALL_WIDTH, FIELD_HEIGHT + 2.0, FIELD_DEPTH))));
    scene.world_mut().spawn((wall, Transform::from_translation(Vec3::new(0.0, FIELD_HEIGHT / 2.0 + WALL_WIDTH / 2.0, 0.0)).with_scale(Vec3::new(FIELD_WIDTH + 2.0, WALL_WIDTH, FIELD_DEPTH))));
}

fn spawn_bricks(scene: &mut Scene, assets: &Assets) {
    let brick = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(1.0, 0.0, 1.0)));

    for i in 0..BRICK_COUNT_X {
        for j in 0..BRICK_COUNT_Y {
            let x = -FIELD_WIDTH / 2.0 + i as f32 * BRICK_WIDTH + BRICK_WIDTH / 2.0;
            let y = FIELD_HEIGHT / 2.0 - j as f32 * BRICK_HEIGHT - BRICK_HEIGHT / 2.0;
            scene.world_mut().spawn((Brick, brick, Transform::from_translation(Vec3::new(x, y, 0.0)).with_scale(Vec3::new(BRICK_WIDTH - 2.0 * BRICK_GAP, BRICK_HEIGHT - 2.0 * BRICK_GAP, FIELD_DEPTH))));
        }
    }
}

impl Game {
    /// Ce que le panneau doit afficher.
    fn hud_values(&self, status: Status) -> Hud {
        let world = self.scene.world();
        Hud { score: world.resource::<Score>().0, lives: world.resource::<Lives>().0, status }
    }
}

impl GameState for Game {
    fn on_enter(&mut self) -> Result<(), GameError> {
        let music = self.audio.play_music(SONG)?;
        music.set_volume(MUSIC_VOLUME);

        self.music = Some(music);
        self.sounds = Some(Sounds {
            paddle: self.audio.load_sound(format!("{SOUND_FOLDER}/paddle.strudel"))?,
            brick: self.audio.load_sound(format!("{SOUND_FOLDER}/brick.strudel"))?,
            wall: self.audio.load_sound(format!("{SOUND_FOLDER}/wall.strudel"))?,
            lost: self.audio.load_sound(format!("{SOUND_FOLDER}/lost.strudel"))?,
            win: self.audio.load_sound(format!("{SOUND_FOLDER}/win.strudel"))?,
        });
        Ok(())
    }

    /// Une fois par image : retenir ce que le joueur demande.
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }

        if frame.input.is_key_pressed(KeyCode::KeyP) {
            commands.push(Box::new(Pause { hud: self.hud_values(Status::Paused), sender: self.hud.clone(), audio: self.audio.clone() }));
        }

        let right = frame.input.is_key_down(KeyCode::ArrowRight) as i8;
        let left = frame.input.is_key_down(KeyCode::ArrowLeft) as i8;
        self.scene.world_mut().resource_mut::<PaddleInput>().0 = f32::from(right - left);

        Ok(())
    }

    /// Soixante fois par seconde, quel que soit l'écran : faire avancer le jeu.
    fn update(&mut self, step: Duration, commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);

        let events = std::mem::take(&mut self.scene.world_mut().resource_mut::<GameEvents>().0);
        if let Some(sounds) = &self.sounds {
            for event in events {
                match event {
                    GameEvent::PaddleHit => self.audio.play(&sounds.paddle),
                    GameEvent::WallHit => self.audio.play(&sounds.wall),
                    GameEvent::BrickBroken => self.audio.play(&sounds.brick),
                    GameEvent::BallLost => {
                        self.audio.play(&sounds.lost);
                        self.music_low_time = sounds.lost.duration();
                    }
                }
            }

            self.music_low_time = (self.music_low_time - step.as_secs_f32()).max(0.0);
            if let Some(music) = &self.music {
                // 1 : musique basse, 0 : musique normale. Entre les deux pendant la dernière demi-seconde.
                let low = (self.music_low_time / MUSIC_FADE).min(1.0);
                music.set_volume(MUSIC_VOLUME + (MUSIC_LOW_VOLUME - MUSIC_VOLUME) * low);
            }
        }

        //On envoie les données de l'ecs au hud
        let world = self.scene.world_mut();
        let remaining_lives = world.resource::<Lives>().0;
        let remaining_bricks = world.query_filtered::<(), With<Brick>>().iter(world).count();

        let mut status = Status::Playing;

        if remaining_lives == 0 {
            status = Status::Lost
        }

        if remaining_bricks == 0 {
            status = Status::Won
        }

        self.hud.send(self.hud_values(status));

        if let Some(music) = &self.music {
            let progress = 1.0 - remaining_bricks as f32 / (BRICK_COUNT_X * BRICK_COUNT_Y) as f32;
            music.set_param("energy", progress); // le son s'ouvre peu à peu
            music.set_track("pluck", progress > 0.25); // la mélodie entre au quart du mur
        }

        if status == Status::Lost || status == Status::Won {
            if status == Status::Won
                && let Some(sounds) = &self.sounds
            {
                self.audio.play(&sounds.win);
            }

            commands.push(Box::new(GameOver { assets: self.assets.clone(), hud: self.hud.clone(), audio: self.audio.clone() }));
        }

        Ok(())
    }

    /// Une fois par image : montrer la scène au rendu.
    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
