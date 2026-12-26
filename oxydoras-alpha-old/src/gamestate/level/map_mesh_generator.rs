use glam::{Vec2, Vec3};
use oxydoras_core::engine::services::asset_service::assets::mesh::{Mesh, Vertex};
use oxydoras_core::engine::services::asset_service::handles::MaterialHandle;

use crate::error::AlphaError;
use crate::gamestate::level::map_chunk::MapChunkComponent;
use crate::gamestate::level::map_grid::{MapGrid, Tile};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ChunkMeshRange {
    pub chunk: MapChunkComponent,
    pub first_index: u32,
    pub vertex_offset: i32,
    pub index_count: u32,
    pub local_center: Vec3,
}

pub(crate) struct ChunkMeshBatch {
    pub mesh: Mesh,
    pub ranges: Vec<ChunkMeshRange>,
}

pub(crate) fn generate_chunk_mesh(grid: &MapGrid, chunk: &MapChunkComponent, material: MaterialHandle, cell_size: f32, wall_height: f32,) -> Result<Mesh, AlphaError> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for z in chunk.origin[1]..chunk.origin[1] + chunk.size[1] {
        for x in chunk.origin[0]..chunk.origin[0] + chunk.size[0] {
            let local_x = (x - chunk.origin[0]) as f32 * cell_size;
            let local_z = (z - chunk.origin[1]) as f32 * cell_size;
            let x1 = local_x + cell_size;
            let z1 = local_z + cell_size;

            add_quad(
                &mut vertices,
                &mut indices,
                [
                    Vec3::new(local_x, 0.0, local_z),
                    Vec3::new(local_x, 0.0, z1),
                    Vec3::new(x1, 0.0, z1),
                    Vec3::new(x1, 0.0, local_z),
                ],
                Vec3::Y,
            )?;

            if grid.tile(x, z) != Some(Tile::Wall) {
                continue;
            }

            add_quad(
                &mut vertices,
                &mut indices,
                [
                    Vec3::new(local_x, wall_height, local_z),
                    Vec3::new(local_x, wall_height, z1),
                    Vec3::new(x1, wall_height, z1),
                    Vec3::new(x1, wall_height, local_z),
                ],
                Vec3::Y,
            )?;

            if grid.tile(x.wrapping_sub(1), z) != Some(Tile::Wall) {
                add_quad(
                    &mut vertices,
                    &mut indices,
                    [
                        Vec3::new(local_x, 0.0, z1),
                        Vec3::new(local_x, wall_height, z1),
                        Vec3::new(local_x, wall_height, local_z),
                        Vec3::new(local_x, 0.0, local_z),
                    ],
                    Vec3::NEG_X,
                )?;
            }
            if grid.tile(x + 1, z) != Some(Tile::Wall) {
                add_quad(
                    &mut vertices,
                    &mut indices,
                    [
                        Vec3::new(x1, 0.0, local_z),
                        Vec3::new(x1, wall_height, local_z),
                        Vec3::new(x1, wall_height, z1),
                        Vec3::new(x1, 0.0, z1),
                    ],
                    Vec3::X,
                )?;
            }
            if grid.tile(x, z.wrapping_sub(1)) != Some(Tile::Wall) {
                add_quad(
                    &mut vertices,
                    &mut indices,
                    [
                        Vec3::new(x1, 0.0, local_z),
                        Vec3::new(local_x, 0.0, local_z),
                        Vec3::new(local_x, wall_height, local_z),
                        Vec3::new(x1, wall_height, local_z),
                    ],
                    Vec3::NEG_Z,
                )?;
            }
            if grid.tile(x, z + 1) != Some(Tile::Wall) {
                add_quad(
                    &mut vertices,
                    &mut indices,
                    [
                        Vec3::new(local_x, 0.0, z1),
                        Vec3::new(x1, 0.0, z1),
                        Vec3::new(x1, wall_height, z1),
                        Vec3::new(local_x, wall_height, z1),
                    ],
                    Vec3::Z,
                )?;
            }
        }
    }

    Ok(Mesh::new(material)
        .with_vertices_vec(vertices)
        .with_indices_vec(indices))
}

pub(crate) fn aggregate_chunk_meshes(
    chunks: Vec<(MapChunkComponent, Mesh)>,
) -> Result<ChunkMeshBatch, AlphaError> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut ranges = Vec::with_capacity(chunks.len());
    let mut material_handle = None;

    for (chunk, mesh) in chunks {
        let chunk_material = mesh
            .material_handle
            .ok_or_else(|| AlphaError::GenericError("mesh de chunk sans matériau".into()))?;

        if let Some(material) = material_handle {
            if material != chunk_material {
                return Err(AlphaError::GenericError(
                    "les meshes de chunks doivent utiliser le même matériau".into(),
                ));
            }
        } else {
            material_handle = Some(chunk_material);
        }

        let first_index = u32::try_from(indices.len())
            .map_err(|_| AlphaError::GenericError("plage d'indices trop volumineuse".into()))?;
        let vertex_offset = i32::try_from(vertices.len())
            .map_err(|_| AlphaError::GenericError("offset de vertices trop volumineux".into()))?;
        let index_count = u32::try_from(mesh.indices.len())
            .map_err(|_| AlphaError::GenericError("plage d'indices trop volumineuse".into()))?;
        first_index
            .checked_add(index_count)
            .ok_or_else(|| AlphaError::GenericError("plage d'indices trop volumineuse".into()))?;

        if let Some(max_index) = mesh.indices.iter().copied().max() {
            let max_index = usize::try_from(max_index)
                .map_err(|_| AlphaError::GenericError("indice de vertex invalide".into()))?;
            if max_index >= mesh.vertices.len() {
                return Err(AlphaError::GenericError(
                    "un indice de mesh de chunk référence un vertex inexistant".into(),
                ));
            }

            let max_index = i32::try_from(max_index)
                .map_err(|_| AlphaError::GenericError("indice de vertex trop élevé".into()))?;
            vertex_offset
                .checked_add(max_index)
                .ok_or_else(|| AlphaError::GenericError("index de vertex trop élevé".into()))?;
        }

        ranges.push(ChunkMeshRange {
            chunk,
            first_index,
            vertex_offset,
            index_count,
            local_center: mesh.local_center,
        });
        vertices.extend(mesh.vertices);
        indices.extend(mesh.indices);
    }

    let mesh = match material_handle {
        Some(material) => Mesh::new(material),
        None => Mesh::default(),
    }
    .with_vertices_vec(vertices)
    .with_indices_vec(indices);

    Ok(ChunkMeshBatch { mesh, ranges })
}

fn add_quad(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    positions: [Vec3; 4],
    normal: Vec3,
) -> Result<(), AlphaError> {
    let first = u32::try_from(vertices.len())
        .map_err(|_| AlphaError::GenericError("mesh de chunk trop volumineux".into()))?;
    first
        .checked_add(3)
        .ok_or_else(|| AlphaError::GenericError("mesh de chunk trop volumineux".into()))?;

    let uv = [
        Vec2::new(0.0, 0.0),
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, 0.0),
    ];
    for (position, texture) in positions.into_iter().zip(uv) {
        vertices.push(Vertex::new(position, texture, normal));
    }
    indices.extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);

    Ok(())
}
