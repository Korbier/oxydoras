use bitflags::bitflags;
use oxydoras_vulkan::wrappers::buffer::Buffer;

#[derive(Debug)]
pub enum GpuResource<T> {
    Missing,
    Queued,
    Loading(TextureLoadingState<T>),
    Ready(T),
    Failed,
}

impl<T> GpuResource<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            GpuResource::Ready(resource) => Some(resource),
            _ => None
        }
    }
}

#[derive(Debug)]
pub struct TextureLoadingState<T> {
    pub resource: T,
    pub current_mip: u32,
    pub total_mips: u32,
    pub completed_rows: u32,
    pub total_rows: u32,
    pub rows_per_chunk: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum TextureUsage {
    ColorTexture,
    DataTexture
}

pub struct DrawResources<'a> {
    pub mesh: &'a GpuMesh,
    pub material_index: u32,
}

#[derive(Debug)]
pub struct GpuMesh {
    pub vertex_buffer: Buffer,
    pub index_buffer: Buffer,
    pub vertex_count: u32,
    pub index_count: u32,
}

bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct GpuMaterialTexture: u32 {
        const ALBEDO             = 1 << 0;
        const EMISSIVE           = 1 << 1;
        const NORMAL_MAP         = 1 << 2;
        const METALLIC_ROUGHNESS_AO = 1 << 3;
    }
}

bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct GpuMaterialProperty: u32 {
        const ALPHA_MASK  = 1 << 0;
        const ALPHA_BLEND = 1 << 1;
    }
}

/// Doit rester strictement identique à la struct `GpuMaterial` des shaders (std430).
#[repr(C, align(16))]
#[derive(Copy, Clone, Debug)]
pub struct GpuMaterial {

    pub properties: u32,
    pub textures: u32,
    pub albedo_texture_index: u32,
    pub normal_map_texture_index: u32,

    pub emissive_texture_index: u32,
    /// Texture ORM : occlusion (R), roughness (G), metallic (B).
    pub metallic_roughness_ao_texture_index: u32,
    pub metallic_factor: f32,
    pub roughness_factor: f32,

    pub base_color: [f32;4],

    pub emissive_factor_color: [f32;4],

    /// 0.0 = pas d'occlusion (le canal R de la texture ORM est ignoré).
    pub occlusion_strength_factor: f32,
    pub alpha_cutoff_factor: f32,
    pub _pad0: f32,
    pub _pad1: f32,

}

impl Default for GpuMaterial {
    fn default() -> Self {
        GpuMaterial {
            properties: 0,
            textures: 0,
            base_color: [1.0, 1.0, 1.0, 1.0],
            emissive_factor_color: [0.0, 0.0, 0.0, 1.0],
            albedo_texture_index: u32::MAX,
            emissive_texture_index: u32::MAX,
            normal_map_texture_index: u32::MAX,
            metallic_roughness_ao_texture_index: u32::MAX,
            metallic_factor: 1.0,
            roughness_factor: 1.0,
            occlusion_strength_factor: 0.0,
            alpha_cutoff_factor: 1.0,
            _pad0: 0.0,
            _pad1: 0.0,
        }
    }
}
