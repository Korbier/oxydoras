use bevy_ecs::component::Component;
use glam::{Vec3, Vec4};
use crate::common::color::Color;

/// Lumière directionnelle.
#[derive(Component, Clone, Copy, Debug)]
pub struct DirectionalLightComponent {
    pub color: Color,
    pub intensity: f32,
    pub direction: Vec3
}

/// Lumière ponctuelle.
#[derive(Component, Clone, Copy, Debug)]
pub struct PointLightComponent {
    pub color: Color,
    pub intensity: f32,
    pub attenuation: Vec3,
    pub position: Vec3
}

/// Projecteur.
#[derive(Component, Clone, Copy, Debug)]
pub struct SpotLightComponent {
    pub color: Color,
    pub intensity: f32,
    pub cutoff: Vec4, // x: inner, y: outer (cosine)
    pub attenuation: Vec3,
    pub direction: Vec3,
    pub position: Vec3
}