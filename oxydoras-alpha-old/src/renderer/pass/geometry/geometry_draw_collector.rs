use crate::renderer::pass::geometry::geometry_data::{DrawData, OpaqueDraw, TransparentDraw};
use crate::renderer::pass::geometry_pass::NOT_SKINNED;
use crate::renderer::uniform::joint_uniform::JointUniform;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::asset_service::assets::material::MaterialProperty;
use oxydoras_core::engine::services::asset_service::assets::model::MeshInstance;
use oxydoras_core::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use oxydoras_core::frame::views::scene_view::SceneView;

pub struct GeometryDrawCollector;

impl GeometryDrawCollector {

    pub fn collect_draw_data(asset_service: &AssetService, gpu_resource_manager: &mut GpuResourceManager, scene_view: &SceneView, joint_data: &JointUniform) -> Result<(Vec<OpaqueDraw>, Vec<TransparentDraw>), CoreError> {

        let mut mesh_instance: Vec<MeshInstance> = Vec::new();
        let mut opaques: Vec<OpaqueDraw> = Vec::new();
        let mut transparents: Vec<TransparentDraw> = Vec::new();

        for (model_index, model_object) in scene_view.models.iter().enumerate() {

            if !model_object.visible {
                continue;
            }

            if let Some(cpu_model) = asset_service.cache.get_model(&model_object.model) {

                cpu_model.mesh_transforms_into(model_object.node_matrices.as_deref(), &mut mesh_instance);

                for instance in &mesh_instance {

                    let mesh_handle = &instance.mesh;

                    let Some(cpu_mesh) = asset_service.cache.get_ready_mesh(mesh_handle) else {
                        continue;
                    };

                    let Some(material_handle) = cpu_mesh.material_handle else {
                        continue;
                    };

                    gpu_resource_manager.request_mesh(mesh_handle.clone());
                    gpu_resource_manager.request_material(material_handle.clone());

                    let mesh_matrix = model_object.transform * instance.transform;

                    let joint_offset = instance.skin
                        .and_then(|skin| joint_data.joint_offset(model_index, skin))
                        .unwrap_or(NOT_SKINNED);

                    let is_transparent = asset_service.cache
                        .get_ready_material(&material_handle)
                        .and_then(|material| material.get_boolean_property(&MaterialProperty::BOOLEAN_ALPHA_BLEND))
                        == Some(true);

                    let local_center = instance
                        .draw_range
                        .map_or(cpu_mesh.local_center, |range| range.local_center);

                    if is_transparent {
                        let world_center = mesh_matrix.transform_point3(local_center);
                        transparents.push(TransparentDraw {
                            data: DrawData {
                                mesh_handle: * mesh_handle,
                                material_handle,
                                model_matrix: mesh_matrix,
                                joint_offset,
                                draw_range: instance.draw_range,
                            },
                            distance_squared: world_center.distance_squared(scene_view.world_data.camera_position),
                        });
                    } else {
                        opaques.push(OpaqueDraw {
                            data: DrawData {
                                mesh_handle: * mesh_handle,
                                material_handle,
                                model_matrix: mesh_matrix,
                                joint_offset,
                                draw_range: instance.draw_range,
                            }
                        });
                    }
                }
            }
        }

        transparents.sort_by(|a, b| b.distance_squared.total_cmp(&a.distance_squared));

        Ok((opaques, transparents))

    }

}