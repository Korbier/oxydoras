use crate::error::AlphaError;
use crate::gamestate::level::level_file::{LevelFile, Material, Model as ModelFile};
use crate::gamestate::level::level_validation_error::LevelValidationError;
use crate::gamestate::level::map_chunk::{MapChunkComponent, MapChunks};
use crate::gamestate::level::map_grid::MapGrid;
use crate::gamestate::level::map_mesh_generator::{
    aggregate_chunk_meshes, generate_chunk_mesh,
};
use glam::Vec3;
use oxydoras_core::common::color::Color;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::asset_service::assets::model::{
    MeshDrawRange, Model as AssetModel,
};
use oxydoras_core::game_state::scene::components::light_component::DirectionalLightComponent;
use oxydoras_core::game_state::scene::components::model_component::ModelComponent;
use oxydoras_core::game_state::scene::components::transform_component::TransformComponent;
use oxydoras_core::game_state::scene::resources::material_resource::{
    MaterialResource, MaterialResources,
};
use oxydoras_core::game_state::scene::resources::model_resource::{ModelResource, ModelResources};
use oxydoras_core::game_state::scene::scene::{Scene, SceneDescription};
use std::fs;
use std::path::Path;
use oxydoras_core::game_state::scene::components::visible_component::VisibilityComponent;

pub const CHUNK_SIZE: usize = 3;
pub const CELL_SIZE: f32 = 1.0;
pub const WALL_HEIGHT: f32 = 2.0;

pub struct LevelLoader {}

impl LevelLoader {
    pub fn load_from_file(
        level_path: &str,
        description: SceneDescription,
        asset_service: &mut AssetService,
    ) -> Result<Scene, AlphaError> {

        let level_file = LevelLoader::load(level_path)?;

        let grid = LevelLoader::validate(&level_file).map_err(|err| match err {
            LevelValidationError::MapError(message) => {
                LevelValidationError::MapError(format!("'{level_path}' : {message}"))
            }
        })?;

        let chunks = LevelLoader::build_chunks(&grid);
        let mut scene = Scene::new(description)?;
        scene.ecs_world.spawn(DirectionalLightComponent {
            color: Color::WHITE,
            intensity: 1.0,
            direction: Vec3::NEG_Y,
        });

        let material_resources = LevelLoader::load_materials(&level_file.resources.materials, asset_service)?;
        let map_material = material_resources
            .data
            .first()
            .map(|material| material.handle)
            .ok_or_else(|| AlphaError::GenericError(format!("aucun matériau défini pour générer la géométrie du niveau '{level_path}'")))?;

        let model_resources = LevelLoader::load_models(&level_file.resources.models, asset_service)?;

        LevelLoader::configure_top_down_camera(&mut scene, &grid);
        let meshes = chunks
            .data
            .iter()
            .map(|chunk| {
                let mesh = generate_chunk_mesh(&grid, chunk, map_material, CELL_SIZE, WALL_HEIGHT)?;
                Ok((*chunk, mesh))
            })
            .collect::<Result<Vec<_>, AlphaError>>()?;

        let chunk_mesh_batch = aggregate_chunk_meshes(meshes)?;
        let mesh_handle = asset_service.insert_mesh(chunk_mesh_batch.mesh);
        for range in chunk_mesh_batch.ranges {
            let chunk = range.chunk;
            let origin = Vec3::new(
                chunk.origin[0] as f32 * CELL_SIZE,
                0.0,
                chunk.origin[1] as f32 * CELL_SIZE,
            );
            let model = AssetModel::new(vec![mesh_handle]).with_mesh_draw_range(
                mesh_handle,
                MeshDrawRange {
                    first_index: range.first_index,
                    vertex_offset: range.vertex_offset,
                    index_count: range.index_count,
                    local_center: range.local_center,
                },
            )?;
            let model_handle = asset_service.insert_model(model);
            scene.ecs_world.spawn((
                ModelComponent::new(model_handle),
                TransformComponent::from_trs(origin, Vec3::ZERO, Vec3::ONE),
                VisibilityComponent::visible(),
                chunk,
            ));
        }

        scene.ecs_world.insert_resource(material_resources);
        scene.ecs_world.insert_resource(model_resources);

        scene.ecs_world.insert_resource(grid);
        scene.ecs_world.insert_resource(chunks);

        Ok(scene)
    }

    fn load_materials(
        materials: &[Material],
        asset_service: &mut AssetService,
    ) -> Result<MaterialResources, AlphaError> {
        let mut material_resources = MaterialResources::new();

        for material in materials {
            let handle = asset_service.request_material(&material.path, &material.file)?;

            material_resources.data.push(MaterialResource {
                name: material.name.clone(),
                handle: handle.clone(),
            });

            println!(
                "Material {}/{} loaded (handle={})",
                &material.path, &material.file, handle
            );
        }

        Ok(material_resources)
    }

    fn load_models(
        models: &[ModelFile],
        asset_service: &mut AssetService,
    ) -> Result<ModelResources, AlphaError> {
        let mut model_resources = ModelResources::new();

        for model in models {
            let handle = asset_service.request_model(&model.path, &model.file)?;

            model_resources.data.push(ModelResource {
                name: model.name.clone(),
                handle: handle.clone(),
            });

            println!(
                "Model {}/{} loaded (handle={})",
                &model.path, &model.file, handle
            );
        }

        Ok(model_resources)
    }

    fn load(path: impl AsRef<Path>) -> Result<LevelFile, AlphaError> {
        let path = path.as_ref();

        let file_content = &fs::read_to_string(path).map_err(|err| {
            AlphaError::LevelLoadingError(format!(
                "impossible de lire '{}' : {err}",
                path.display()
            ))
        })?;

        let level: LevelFile = toml::from_str(file_content).map_err(|err| {
            AlphaError::LevelLoadingError(format!(
                "fichier TOML invalide '{}' : {err}",
                path.display()
            ))
        })?;

        Ok(level)
    }

    fn validate(level: &LevelFile) -> Result<MapGrid, LevelValidationError> {
        MapGrid::from_map(&level.map)
    }

    fn build_chunks(grid: &MapGrid) -> MapChunks {
        let mut data = Vec::new();
        for (chunk_z, z) in (0..grid.height()).step_by(CHUNK_SIZE).enumerate() {
            for (chunk_x, x) in (0..grid.width()).step_by(CHUNK_SIZE).enumerate() {
                data.push(MapChunkComponent {
                    coordinates: [chunk_x, chunk_z],
                    origin: [x, z],
                    size: [
                        CHUNK_SIZE.min(grid.width() - x),
                        CHUNK_SIZE.min(grid.height() - z),
                    ],
                });
            }
        }
        MapChunks { data }
    }

    fn configure_top_down_camera(scene: &mut Scene, grid: &MapGrid) {
        let center_x = grid.width() as f32 * CELL_SIZE * 0.5;
        let center_z = grid.height() as f32 * CELL_SIZE * 0.5;
       // let aspect_ratio = if scene.projection.width() > 0.0 && scene.projection.height() > 0.0 {
        //    scene.projection.width() / scene.projection.height()
       // } else {
       //     1.0
       // };
        //let tan_half_fov = (scene.projection.fov().to_radians() * 0.5).tan();
        //let distance_to_fit = (grid.height() as f32 * CELL_SIZE * 0.5 / tan_half_fov)
        //    .max(grid.width() as f32 * CELL_SIZE * 0.5 / (tan_half_fov * aspect_ratio));
        //let camera_height = WALL_HEIGHT + distance_to_fit;

        scene.camera.set(
            Vec3::new(center_x, 0.0, center_z),
            Vec3::new(center_x, 2.0, center_z),
        );
        scene.camera.up = Vec3::NEG_Z;
    }
}
