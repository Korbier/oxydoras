use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use crate::renderer::pass::geometry::geometry_data::DrawData;
use crate::renderer::pass::geometry::resolved_draw::ResolvedDraw;
use crate::renderer::uniform::draw_uniform::InstanceDrawData;

pub struct GeometryDrawResolver;

impl GeometryDrawResolver {

    pub fn resolve_draws<'a>(gpu_resource_manager: &mut GpuResourceManager, draw_data: impl IntoIterator<Item = &'a DrawData>) -> Result<(Vec<InstanceDrawData>, Vec<ResolvedDraw>), CoreError> {

        let mut resolved_draw_data:Vec<InstanceDrawData> = Vec::new();
        let mut resolved_draws: Vec<ResolvedDraw> = Vec::new();

        for draw_item in draw_data {

            if let Some(draw) = gpu_resource_manager.draw_resources_with_material(&draw_item.mesh_handle, &draw_item.material_handle)
            {
                let draw_data_index = u32::try_from(resolved_draw_data.len()).map_err(|_| CoreError::GenericError("Draw data table is too large".into()))?;
                resolved_draw_data.push(InstanceDrawData {
                    model_matrix: draw_item.model_matrix,
                    material_index: draw.material_index,
                    joint_offset: draw_item.joint_offset,
                    _padding: [0; 2],
                });
                let (index_count, first_index, vertex_offset) = draw_item.draw_range
                    .map_or((draw.mesh.index_count, 0, 0), |range| {
                        (range.index_count, range.first_index, range.vertex_offset)
                    });
                resolved_draws.push(ResolvedDraw {
                    vertex_buffer: draw.mesh.vertex_buffer.handle(),
                    index_buffer: draw.mesh.index_buffer.handle(),
                    index_count,
                    first_index,
                    vertex_offset,
                    draw_data_index,
                });
            }
        }

        Ok((resolved_draw_data, resolved_draws))

    }


}