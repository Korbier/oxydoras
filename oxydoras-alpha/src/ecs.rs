use bevy_ecs::prelude::*;
use oxydoras_core::scene::{SimulationStep, Transform};

const PADDLE_SPEED: f32 = 20.0;

#[derive(Component)]
pub struct Paddle;

#[derive(Resource)]
pub struct PaddleInput(pub f32);

//Move paddle system
pub fn move_paddle(step: Res<SimulationStep>, input: Res<PaddleInput>, mut paddles: Query<&mut Transform, With<Paddle>>) {
    for mut transform in &mut paddles {
        transform.translation.x -= input.0 * PADDLE_SPEED * step.0.as_secs_f32();
    }
}