use bevy_ecs::prelude::*;
use oxydoras_core::glam::Vec3;
use oxydoras_core::scene::{PreviousTransform, SimulationStep, Transform};

pub const FIELD_WIDTH: f32 = 28.0;
pub const FIELD_HEIGHT: f32 = 16.0;
pub const FIELD_DEPTH: f32 = 1.0;

pub const WALL_WIDTH: f32 = 2.0;

pub const PADDLE_WIDTH: f32 = 3.0;
pub const PADDLE_HEIGHT: f32 = 0.2;
pub const PADDLE_SPEED: f32 = 20.0;
pub const PADDLE_LIMIT: f32 = FIELD_WIDTH / 2.0 - PADDLE_WIDTH / 2.0;

pub const BALL_RADIUS: f32 = 0.25;
pub const BALL_INITIAL_SPEED: Vec3 = Vec3::new(10.0, 10.0, 0.0);
pub const BALL_INITIAL_POS: Vec3 = Vec3::ZERO;
pub const BALL_LIMIT_X: f32 = FIELD_WIDTH / 2.0 - BALL_RADIUS;
pub const BALL_LIMIT_Y: f32 = FIELD_HEIGHT / 2.0 - BALL_RADIUS;
/// L'angle avec la verticale quand la balle touche le bord de la raquette. Au-delà de 60°, elle mettrait trop longtemps à remonter.
pub const BALL_MAX_ANGLE: f32 = 60.0_f32.to_radians();
pub const BALL_LOST_Y: f32 = -FIELD_HEIGHT / 2.0 - BALL_RADIUS;

pub const BRICK_COUNT_X: u32 = 30;
pub const BRICK_COUNT_Y: u32 = 3;
pub const BRICK_WIDTH: f32 = FIELD_WIDTH / BRICK_COUNT_X as f32;
pub const BRICK_HEIGHT: f32 = 1.0;
pub const BRICK_GAP: f32 = 0.05;
pub const BRICK_SCORE: u32 = 10;

pub const LIVE_INITIAL_VALUE: u32 = 5;

/// La musique laisse de la place aux bruitages. De 0 à 1.
pub const MUSIC_VOLUME: f32 = 0.4;
/// Pendant un son important, comme la balle perdue.
pub const MUSIC_LOW_VOLUME: f32 = 0.15;
/// Le temps que met la musique à remonter, en secondes.
pub const MUSIC_FADE: f32 = 0.5;

#[derive(Component)]
pub struct Paddle;

#[derive(Resource)]
pub struct PaddleInput(pub f32);

#[derive(Component)]
pub struct Ball;

#[derive(Component)]
pub struct Velocity(pub Vec3);

#[derive(Component)]
pub struct Brick;

#[derive(Resource)]
pub struct Score(pub u32);

#[derive(Resource)]
pub struct Lives(pub u32);

/// Ce qui s'entend. Les règles le notent ici sans jouer de son, et `Game` s'en charge après chaque pas.
pub enum GameEvent {
    PaddleHit,
    WallHit,
    BrickBroken,
    BallLost,
}

#[derive(Resource)]
pub struct GameEvents(pub Vec<GameEvent>);

//Move paddle system
pub fn move_paddle(step: Res<SimulationStep>, input: Res<PaddleInput>, mut paddles: Query<&mut Transform, With<Paddle>>) {
    for mut transform in &mut paddles {
        let x = transform.translation.x + input.0 * PADDLE_SPEED * step.0.as_secs_f32();
        transform.translation.x = x.clamp(-PADDLE_LIMIT, PADDLE_LIMIT);
    }
}

//Move ball system
pub fn move_ball(step: Res<SimulationStep>, mut balls: Query<(&mut Transform, &Velocity), With<Ball>>) {
    for (mut transform, velocity) in &mut balls {
        transform.translation += velocity.0 * step.0.as_secs_f32();
    }
}

pub fn bounce_on_walls(mut events: ResMut<GameEvents>, mut balls: Query<(&Transform, &mut Velocity), With<Ball>>) {
    for (transform, mut velocity) in &mut balls {
        let before = velocity.0;

        if transform.translation.x < -BALL_LIMIT_X {
            velocity.0.x = velocity.0.x.abs();
        }
        if transform.translation.x > BALL_LIMIT_X {
            velocity.0.x = -velocity.0.x.abs();
        }
        if transform.translation.y > BALL_LIMIT_Y {
            velocity.0.y = -velocity.0.y.abs();
        }

        if velocity.0 != before {
            events.0.push(GameEvent::WallHit);
        }
    }
}

/// Le joueur vise avec la raquette : au centre, la balle repart tout droit, et plus elle touche près d'un bord, plus elle part de ce côté.
pub fn bounce_on_paddle(mut events: ResMut<GameEvents>, mut balls: Query<(&Transform, &mut Velocity), With<Ball>>, paddles: Query<&Transform, With<Paddle>>) {
    let Ok(paddle) = paddles.single() else { return };

    for (ball, mut velocity) in &mut balls {
        let offset = ball.translation - paddle.translation; // de la raquette vers la balle
        let overlap_x = PADDLE_WIDTH / 2.0 + BALL_RADIUS - offset.x.abs();
        let overlap_y = PADDLE_HEIGHT / 2.0 + BALL_RADIUS - offset.y.abs();

        if overlap_x > 0.0 && overlap_y > 0.0 {
            if offset.y > 0.0 {
                // Le contact peut durer deux pas. Au second, la balle remonte déjà : un seul son.
                if velocity.0.y < 0.0 {
                    events.0.push(GameEvent::PaddleHit);
                }
                // -1 au bord gauche, 0 au centre, 1 au bord droit.
                let impact = (offset.x / (PADDLE_WIDTH / 2.0)).clamp(-1.0, 1.0);
                let angle = impact * BALL_MAX_ANGLE;
                // Seule la direction change : la balle garde sa vitesse.
                velocity.0 = Vec3::new(angle.sin(), angle.cos(), 0.0) * velocity.0.length();
            } else {
                // Trop tard, elle est déjà sous la raquette : celle-ci la pousse seulement sur le côté.
                velocity.0.x = velocity.0.x.abs() * offset.x.signum();
            }
        }
    }
}

pub fn bounce_on_bricks(mut events: ResMut<GameEvents>, mut commands: Commands, mut score: ResMut<Score>, mut balls: Query<(&Transform, &mut Velocity), With<Ball>>, bricks: Query<(Entity, &Transform), With<Brick>>) {
    for (ball, mut velocity) in &mut balls {
        for (entity, brick) in &bricks {
            let offset = ball.translation - brick.translation; // de la brique vers la balle
            let overlap_x = BRICK_WIDTH / 2.0 + BALL_RADIUS - offset.x.abs();
            let overlap_y = BRICK_HEIGHT / 2.0 + BALL_RADIUS - offset.y.abs();

            if overlap_x > 0.0 && overlap_y > 0.0 {
                score.0 += BRICK_SCORE;
                commands.entity(entity).despawn();
                events.0.push(GameEvent::BrickBroken);
                if overlap_x < overlap_y {
                    velocity.0.x = velocity.0.x.abs() * offset.x.signum();
                } else {
                    velocity.0.y = velocity.0.y.abs() * offset.y.signum();
                }
                break;
            }
        }
    }
}

/// Remet au centre une balle perdue.
pub fn respawn_lost_ball(mut events: ResMut<GameEvents>, mut lives: ResMut<Lives>, mut balls: Query<(&mut Transform, &mut PreviousTransform, &mut Velocity), With<Ball>>) {
    for (mut transform, mut previous, mut velocity) in &mut balls {
        if transform.translation.y < BALL_LOST_Y {
            events.0.push(GameEvent::BallLost);
            lives.0 = lives.0.saturating_sub(1);
            transform.translation = BALL_INITIAL_POS;
            velocity.0 = BALL_INITIAL_SPEED;
            // Sans cela, elle s'afficherait un instant entre le bas du terrain et le centre.
            previous.forget();
        }
    }
}
