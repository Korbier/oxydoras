use bevy_ecs::prelude::*;
use oxydoras_core::scene::{SimulationStep, Transform};

pub const FIELD_WIDTH: f32 = 24.0;
pub const PADDLE_WIDTH: f32 = 3.0;
pub const PADDLE_SPEED: f32 = 20.0;

const PADDLE_LIMIT: f32 = FIELD_WIDTH / 2.0 - PADDLE_WIDTH / 2.0;

#[derive(Component)]
pub struct Paddle;

#[derive(Resource)]
pub struct PaddleInput(pub f32);

//Move paddle system
pub fn move_paddle(step: Res<SimulationStep>, input: Res<PaddleInput>, mut paddles: Query<&mut Transform, With<Paddle>>) {
    for mut transform in &mut paddles {
        let x = transform.translation.x + input.0 * PADDLE_SPEED * step.0.as_secs_f32();
        transform.translation.x = x.clamp(-PADDLE_LIMIT, PADDLE_LIMIT);
    }
}
