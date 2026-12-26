use crate::engine::services::asset_service::handles::{MaterialHandle, MeshHandle, ModelHandle, TextureHandle};
use crate::engine::services::asset_service::assets::material::Material;
use crate::engine::services::asset_service::assets::mesh::Mesh;
use crate::engine::services::asset_service::assets::model::Model;
use crate::engine::services::asset_service::assets::texture::Texture;

pub enum AssetLoadRequest {
    Model {
        path: String,
        filename: String,
        model_handle: ModelHandle,
    },
    Texture {
        path: String,
        filename: String,
        texture_handle: TextureHandle,
    },
    BinaryTexture {
        width: u32,
        height: u32,
        data: Vec<u8>,
        texture_handle: TextureHandle,
    },
    Material {
        path: String,
        filename: String,
        material_handle: MaterialHandle,
    },
}

pub enum AssetLoadResult {
    Material {
        material_handle: MaterialHandle,
        loaded_material: LoadedMaterial,
    },
    MaterialFailed {
        material_handle: MaterialHandle,
        path: String,
        filename: String,
        error: String,
    },
    Model {
        model_handle: ModelHandle,
        loaded_model: LoadedModel,
    },
    ModelFailed {
        model_handle: ModelHandle,
        path: String,
        filename: String,
        error: String,
    },
    Texture {
        texture_handle: TextureHandle,
        loaded_texture: LoadedTexture,
    },
    TextureFailed {
        texture_handle: TextureHandle,
        path: String,
        filename: String,
        error: String,
    },
    BinaryTextureFailed {
        texture_handle: TextureHandle,
        error: String,
    },
}

pub struct LoadedModel {
    pub textures: Vec<(TextureHandle, Texture)>,
    pub materials: Vec<(MaterialHandle, Material)>,
    pub meshes: Vec<(MeshHandle, Mesh)>,
    pub model: Model,
}

pub struct LoadedTexture {
    pub texture: Texture
}

pub struct LoadedMaterial {
    pub textures: Vec<(TextureHandle, Texture)>,
    pub material: Material,
}