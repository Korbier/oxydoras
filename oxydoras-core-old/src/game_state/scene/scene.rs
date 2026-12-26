use bevy_ecs::prelude::{Entity, QueryState, Schedule, World};
use glam::{Mat4, Vec3};
use crate::common::error::CoreError;
use crate::engine::services::asset_service::asset_cache::AssetCache;
use crate::frame::views::scene_view::{AnimationInfo, WorldData, ModelObject, SceneView, DirectionalLight, PointLight, SpotLight, Material};
use crate::game_state::scene::camera::Camera;
use crate::game_state::scene::components::animation_player_component::AnimationPlayerComponent;
use crate::game_state::scene::components::light_component::{DirectionalLightComponent, PointLightComponent, SpotLightComponent};
use crate::game_state::scene::components::model_component::{ModelComponent};
use crate::game_state::scene::components::transform_component::TransformComponent;
use crate::game_state::scene::components::visible_component::VisibilityComponent;
use crate::game_state::scene::projection::Projection;
use crate::game_state::scene::resources::material_resource::{MaterialResources};

#[derive(Clone)]
pub struct SceneDescription {
    pub width: f32,
    pub height: f32,
    pub fov: f32,
    pub near_plane: f32,
    pub far_plane: f32,
}

impl SceneDescription {

    pub fn new(width: f32, height: f32, fov: f32, near_plane: f32, far_plane: f32) -> Self {
        SceneDescription {
            width,
            height,
            fov,
            near_plane,
            far_plane,
        }
    }

    pub fn default(width: f32, height: f32) -> Self {
        SceneDescription {
            width,
            height,
            fov: 60.0,
            near_plane: 0.1,
            far_plane: 1000.0,
        }
    }

}

type ModelQuery<'w> = (Entity, &'w ModelComponent, &'static TransformComponent, Option<&'w VisibilityComponent>, Option<&'w AnimationPlayerComponent>,);
type AnimationQuery = (&'static ModelComponent, &'static mut AnimationPlayerComponent,);
type DirectionlLightQuery<'w> = (Entity, &'w DirectionalLightComponent, Option<&'w VisibilityComponent>,);
type PointLightQuery<'w> = (Entity, &'w PointLightComponent, Option<&'w VisibilityComponent>,);
type SpotLightQuery<'w> = (Entity, &'w SpotLightComponent, Option<&'w VisibilityComponent>,);

pub struct Scene {

    pub projection: Projection,
    pub camera: Camera,

    pub projection_perspective: Mat4,
    pub projection_orthographic: Mat4,

    pub ecs_world: World,
    pub ecs_schedule: Schedule,

    //ECS Queries
    query_models:  QueryState<ModelQuery<'static>>,
    query_transforms: QueryState<&'static mut TransformComponent>,
    query_animation_players: QueryState<AnimationQuery>,
    query_directional_lights: QueryState<DirectionlLightQuery<'static>>,
    query_point_lights: QueryState<PointLightQuery<'static>>,
    query_spot_lights: QueryState<SpotLightQuery<'static>>,

}

impl Scene {
    pub fn new(description: SceneDescription) -> Result<Self, CoreError> {
        let projection = Projection::new(
            description.width,
            description.height,
            description.fov,
            description.near_plane,
            description.far_plane
        );

        let camera = Camera::new(Vec3::new(0.0, 0.0, -1.0));
        let mut ecs_world = World::new();

        Ok(Scene {
            projection,
            camera,
            projection_perspective: projection.create_perspective_matrix(),
            projection_orthographic: projection.create_orthographic_matrix(),
            ecs_schedule: Schedule::default(),
            query_models: ecs_world.query(),
            query_transforms: ecs_world.query(),
            query_animation_players: ecs_world.query(),
            query_directional_lights: ecs_world.query(),
            query_point_lights: ecs_world.query(),
            query_spot_lights: ecs_world.query(),
            ecs_world,
        })
    }

    pub fn update(&mut self) {
        self.query_transforms
            .iter_mut(&mut self.ecs_world)
            .for_each(|mut transform| {
                transform.begin_update();
            });

        self.camera.begin_update();
    }

    /// Avance les lecteurs d'animation de `dt` secondes (pas fixe) et recalcule la pose de chaque modèle animé.
    /// La pose du pas précédent est conservée pour l'interpolation visuelle faite dans `create_view`.
    /// Un modèle encore en chargement, ou dont le clip n'existe pas, reste dans sa pose de repos.
    pub fn update_animations(&mut self, assets: &AssetCache, dt: f32) {
        for (model, mut player) in self.query_animation_players.iter_mut(&mut self.ecs_world) {

            let Some(model) = assets.get_model(&model.handle) else {
                continue;
            };
            if player.clip_names.len() != model.animations.len() {
                player.clip_names = model.animations.iter().enumerate()
                    .map(|(index, clip)| clip.name.clone().unwrap_or_else(|| format!("Animation #{}", index)))
                    .collect();
            }
            let Some(clip) = model.animations.get(player.clip_index) else {
                continue;
            };

            if player.playing {
                player.time += dt * player.speed;
                if player.looping && clip.duration > 0.0 {
                    player.time = player.time.rem_euclid(clip.duration);
                } else if player.time >= clip.duration {
                    player.time = clip.duration;
                    player.playing = false;
                }
            }

            let mut pose = model.node_tree.rest_pose();
            clip.sample(player.time, &mut pose);
            let matrices = model.node_tree.world_matrices(&pose);
            player.previous_node_matrices = if player.node_matrices.len() == matrices.len() {
                std::mem::take(&mut player.node_matrices)
            } else {
                matrices.clone()
            };
            player.node_matrices = matrices;

        }
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        if width <= 0.0 || height <= 0.0 {
            return;
        }

        self.projection.set_width(width);
        self.projection.set_height(height);
        self.projection_perspective = self.projection.create_perspective_matrix();
        self.projection_orthographic = self.projection.create_orthographic_matrix();
    }
}

impl Scene {

    pub fn create_view(&mut self, interpolation_factor: f32) -> Result<SceneView, CoreError> {

        let views_models: Vec<ModelObject> = self.query_models.iter(&self.ecs_world).map(|(entity, model, transform, visibility, animation)| {
            ModelObject {
                ecs_entity: entity,
                visible: visibility.is_none_or(|visibility| visibility.visible),
                model: model.handle,
                transform: transform.interpolate(interpolation_factor),
                node_matrices: animation
                    .filter(|animation| !animation.node_matrices.is_empty())
                    .map(|animation| animation.interpolated_node_matrices(interpolation_factor)),
                animation: animation
                    .filter(|animation| !animation.clip_names.is_empty())
                    .map(|animation| AnimationInfo {
                        clip_index: animation.clip_index,
                        clip_names: animation.clip_names.clone(),
                    }),
            }
        }).collect();

        let directional_lights: Vec<DirectionalLight> = self.query_directional_lights.iter(&self.ecs_world)
            .map(|(entity, light, visibility)| {
                DirectionalLight {
                    ecs_entity: entity,
                    visible: visibility.is_none_or(|visibility| visibility.visible),
                    color: light.color.to_array_3(),
                    intensity: light.intensity,
                    direction: light.direction
                }
            }).collect();

        let point_lights: Vec<PointLight> = self.query_point_lights.iter(&self.ecs_world)
            .map(|(entity, light, visibility)| {
                PointLight {
                    ecs_entity: entity,
                    visible: visibility.is_none_or(|visibility| visibility.visible),
                    color: light.color.to_array_3(),
                    intensity: light.intensity,
                    attenuation: light.attenuation,
                    position: light.position
                }
            }).collect();

        let spot_lights: Vec<SpotLight> = self.query_spot_lights.iter(&self.ecs_world)
            .map(|(entity, light, visibility)| {
                SpotLight {
                    ecs_entity: entity,
                    visible: visibility.is_none_or(|visibility| visibility.visible),
                    color: light.color.to_array_3(),
                    intensity: light.intensity,
                    attenuation: light.attenuation,
                    cutoff: light.cutoff,
                    position: light.position,
                    direction: light.direction
                }
            }).collect();

        let materials = if let Some(materials) = self.ecs_world.get_resource::<MaterialResources>() {
            let mut i = 0;
            materials.data.iter().map(|m| {
                let material = Material { index: i, name: m.name.clone(), handle: m.handle };
                i += 1;
                material
            }).collect()
        } else {
            Vec::new()
        };

        Ok(SceneView {
            materials,
            world_data: WorldData {
                projection_perspective: self.projection_perspective.clone(),
                projection_orthographic: self.projection_orthographic.clone(),
                view: self.camera.interpolate(interpolation_factor),
                camera_position: self.camera.eye
            },
            models: views_models,
            directional_lights,
            point_lights,
            spot_lights,
        })
    }

}
