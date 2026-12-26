use std::collections::HashMap;
use glam::{Vec3, Vec4};
use crate::common::color::Color;
use crate::common::error::CoreError;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::game_state::scene::components::animation_player_component::AnimationPlayerComponent;
use crate::game_state::scene::components::light_component::{DirectionalLightComponent, PointLightComponent, SpotLightComponent};
use crate::game_state::scene::components::model_component::{MaterialOverrideComponent, ModelComponent};
use crate::game_state::scene::components::transform_component::TransformComponent;
use crate::game_state::scene::components::visible_component::VisibilityComponent;
use crate::game_state::scene::file::scene_file::SceneFile;
use crate::game_state::scene::projection::Projection;
use crate::game_state::scene::resources::material_resource::{MaterialResource, MaterialResources};
use crate::game_state::scene::scene::{Scene, SceneDescription};

pub struct SceneLoader;

impl SceneLoader {

    /// Charge une scène (caméra + entités modèle/transform) depuis un fichier TOML.
    /// Les modèles sont chargés de façon asynchrone via `AssetService::request_model`,
    /// comme pour tout chargement de modèle classique.
    pub fn load_from_file(scene_path: &str, description: SceneDescription, asset_service: &mut AssetService) -> Result<Scene, CoreError> {

        let content = std::fs::read_to_string(scene_path)
            .map_err(|e| CoreError::GenericError(format!("[Scene] impossible de lire le fichier de scène '{}': {}", scene_path, e)))?;

        let scene_file: SceneFile = toml::from_str(&content)
            .map_err(|e| CoreError::GenericError(format!("[Scene] fichier de scène invalide '{}': {}", scene_path, e)))?;

        let mut scene = Scene::new(description)?;


        // La projection du fichier de scène (fov/near/far) prévaut sur celle de
        // SceneDescription si elle est renseignée ; width/height restent fournis par
        // l'appelant (dépendent de la fenêtre, pas de la scène).
        if let Some(projection_file) = scene_file.projection {
            scene.projection = Projection::new(
                scene.projection.width(),
                scene.projection.height(),
                projection_file.fov,
                projection_file.near_plane,
                projection_file.far_plane,
            );
            scene.projection_perspective = scene.projection.create_perspective_matrix();
            scene.projection_orthographic = scene.projection.create_orthographic_matrix();
        }

        scene.camera.set(
            Vec3::from(scene_file.camera.target),
            Vec3::from(scene_file.camera.position),
        );

        let mut models = HashMap::new();
        let mut materials = HashMap::new();
        let mut material_resources = MaterialResources::new();

        for model in scene_file.models {
            let name = model.name.clone();
            models.insert(name, model);
        }

        for material in scene_file.materials {

            let name = material.name.clone();
            let handle = asset_service.request_material(&material.path, &material.file)?;
            materials.insert(name, handle.clone());

            let material_resource = MaterialResource {
                name: material.name.clone(),
                handle: handle.clone(),
            };

            material_resources.data.push(material_resource);

        }

        scene.ecs_world.insert_resource(material_resources);

        for entity in scene_file.entities {

            let model = models.get(&entity.model);
            if model.is_none() {
                panic!("Model {} does not exist", entity.model);
            }
            let model = model.unwrap();

            let model = asset_service.request_model(&model.path, &model.file)?;

            let entity_id = scene.ecs_world.spawn((
                ModelComponent::new(model),
                TransformComponent::from_trs(
                    Vec3::from(entity.translation),
                    Vec3::from(entity.rotation),
                    Vec3::from(entity.scale),
                ),
                VisibilityComponent {
                    visible: true,
                },
            )).id();

            if let Some(material) = entity.material && let Some(material) = materials.get(&material) {
                scene.ecs_world.entity_mut(entity_id).insert(
                    MaterialOverrideComponent::new(material.clone())
                );
            }

            if let Some(clip_index) = entity.animation {
                scene.ecs_world.entity_mut(entity_id).insert(
                    AnimationPlayerComponent::new(clip_index, entity.animation_speed, entity.animation_loop)
                );
            }

        }

        for light in scene_file.lights {

            if let Some(directionals) = light.directional {
                for directional in directionals {
                    scene.ecs_world.spawn((
                        DirectionalLightComponent {
                            color: Color::from_array_3(directional.color).with_alpha(1.0),
                            intensity: directional.intensity,
                            direction: Vec3::from(directional.direction)
                        },
                        VisibilityComponent {
                            visible: true,
                        }
                    ));
                }
            }

            if let Some(points) = light.point {
                for point in points {
                    scene.ecs_world.spawn((
                        PointLightComponent {
                            color: Color::from_array_3(point.color).with_alpha(1.0),
                            intensity: point.intensity,
                            attenuation: Vec3::from(point.attenuation),
                            position: Vec3::from(point.position)
                        },
                        VisibilityComponent {
                            visible: true,
                        }
                    ));
                }
            }

            if let Some(spots) = light.spot {
                for spot in spots {
                    scene.ecs_world.spawn((
                        SpotLightComponent {
                            color: Color::from_array_3(spot.color).with_alpha(1.0),
                            intensity: spot.intensity,
                            cutoff: Vec4::new(spot.inner_cutoff, spot.outer_cutoff, 0.0, 0.0),
                            attenuation: Vec3::from(spot.attenuation),
                            position: Vec3::from(spot.position),
                            direction: Vec3::from(spot.direction)
                        },
                        VisibilityComponent {
                            visible: true,
                        }
                    ));
                }
            }
        }

        Ok(scene)

    }

}