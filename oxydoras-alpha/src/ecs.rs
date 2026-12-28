use bevy_ecs::prelude::*;
use oxydoras_core::glam::Vec3;
use oxydoras_core::scene::{PreviousTransform, SimulationStep, Transform};

pub const FIELD_WIDTH: f32 = 30.0;
pub const FIELD_HEIGHT: f32 = 16.0;
pub const FIELD_DEPTH: f32 = 1.0;

pub const WALL_WIDTH: f32 = 2.0;

pub const PADDLE_WIDTH: f32 = 3.0;
pub const PADDLE_HEIGHT: f32 = 0.2;
pub const PADDLE_SPEED: f32 = 20.0;
pub const PADDLE_LIMIT: f32 = FIELD_WIDTH / 2.0 - PADDLE_WIDTH / 2.0;

pub const BALL_RADIUS: f32 = 0.5;
pub const BALL_INITIAL_SPEED: Vec3 = Vec3::new(10.0, 10.0, 0.0);
pub const BALL_INITIAL_POS: Vec3 = Vec3::ZERO;
pub const BALL_LIMIT_X: f32 = FIELD_WIDTH / 2.0 - BALL_RADIUS;
pub const BALL_LIMIT_Y: f32 = FIELD_HEIGHT / 2.0 - BALL_RADIUS;
pub const BALL_LOST_Y: f32 = -FIELD_HEIGHT / 2.0 - BALL_RADIUS;

pub const BRICK_COUNT_X: u32 = 10;
pub const BRICK_COUNT_Y: u32 = 5;
pub const BRICK_WIDTH: f32 = FIELD_WIDTH / BRICK_COUNT_X as f32;
pub const BRICK_HEIGHT: f32 = 1.0;
pub const BRICK_GAP: f32 = 0.1;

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

pub fn bounce_on_walls(mut balls: Query<(&Transform, &mut Velocity), With<Ball>>) {
    for (transform, mut velocity) in &mut balls {
        if transform.translation.x < -BALL_LIMIT_X {
            velocity.0.x = velocity.0.x.abs();
        }
        if transform.translation.x > BALL_LIMIT_X {
            velocity.0.x = -velocity.0.x.abs();
        }
        if transform.translation.y > BALL_LIMIT_Y {
            velocity.0.y = -velocity.0.y.abs();
        }
    }
}

pub fn bounce_on_paddle(mut balls: Query<(&Transform, &mut Velocity), With<Ball>>, paddles: Query<&Transform, With<Paddle>>) {
    let Ok(paddle) = paddles.single() else { return };

    for (ball, mut velocity) in &mut balls {
        // L'écart entre les deux centres, sans signe.
        let distance = (ball.translation - paddle.translation).abs();
        let touches = distance.x < PADDLE_WIDTH / 2.0 + BALL_RADIUS && distance.y < PADDLE_HEIGHT / 2.0 + BALL_RADIUS;
        if touches && velocity.0.y < 0.0 {
            velocity.0.y = velocity.0.y.abs(); // toujours vers le haut
        }
    }
}

pub fn bounce_on_bricks(mut commands: Commands, mut balls: Query<(&Transform, &mut Velocity), With<Ball>>, bricks: Query<(Entity, &Transform), With<Brick>>) {
    
    for (ball, mut velocity) in &mut balls {
        for (entity, brick) in &bricks {
            // même test `touches` que pour la raquette, avec BRICK_WIDTH et BRICK_HEIGHT
            // si elle touche : commands.entity(entity).despawn(), rebond, puis break
            let distance = (ball.translation - brick.translation).abs();   
            let touche_x = distance.x < PADDLE_WIDTH / 2.0 + BRICK_WIDTH / 2.0;
            let touche_y = distance.y < PADDLE_HEIGHT / 2.0 + BRICK_HEIGHT / 2.0;
            let touches = touche_x && touche_y;

            if touches {
                commands.entity(entity).despawn();
                velocity.0.y = -1.0 * velocity.0.y.abs();
                break;
            }

        }
    }

}

/// Remet au centre une balle perdue.
pub fn respawn_lost_ball(mut balls: Query<(&mut Transform, &mut PreviousTransform, &mut Velocity), With<Ball>>) {
    for (mut transform, mut previous, mut velocity) in &mut balls {
        if transform.translation.y < BALL_LOST_Y {
            transform.translation = BALL_INITIAL_POS;
            velocity.0 = BALL_INITIAL_SPEED;
            // Sans cela, elle s'afficherait un instant entre le bas du terrain et le centre.
            previous.forget();
        }
    }
}
