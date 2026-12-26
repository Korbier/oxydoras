use std::collections::HashMap;
use std::path::PathBuf;
use crate::engine::services::asset_service::asset_resource::AssetResource;
use crate::engine::services::asset_service::assets::material::Material;
use crate::engine::services::asset_service::assets::mesh::Mesh;
use crate::engine::services::asset_service::assets::model::Model;
use crate::engine::services::asset_service::assets::texture::Texture;
use crate::engine::services::asset_service::handles::{MaterialHandle, MeshHandle, ModelHandle, TextureHandle};

pub struct AssetCacheByPath {
    model_cache_by_filename: HashMap<PathBuf,ModelHandle >,
    texture_cache_by_filename: HashMap<PathBuf,TextureHandle >,
    material_cache_by_filename: HashMap<PathBuf,MaterialHandle >,
}

impl AssetCacheByPath {
    pub fn new() -> Self {
        Self {
            model_cache_by_filename: HashMap::new(),
            texture_cache_by_filename: HashMap::new(),
            material_cache_by_filename: HashMap::new(),
        }
    }
}

impl AssetCacheByPath {

    pub fn find_material_by_path(&self, path: &PathBuf) -> Option<&MaterialHandle> {
        self.material_cache_by_filename.get(path)
    }

    pub fn cache_material_with_path(&mut self, path: &PathBuf, handle: &MaterialHandle) {
        self.material_cache_by_filename.insert(path.clone(), handle.clone());
    }

    pub fn remove_material_with_path(&mut self, path: &PathBuf) {
        self.material_cache_by_filename.remove(path);
    }

    pub fn remove_material(&mut self, handle: &MaterialHandle) {
        self.material_cache_by_filename.retain(|_, cached_handle| *cached_handle != *handle);
    }

    pub fn find_model_by_path(&self, path: &PathBuf) -> Option<&ModelHandle> {
        self.model_cache_by_filename.get(path)
    }

    pub fn find_texture_by_path(&self, path: &PathBuf) -> Option<&TextureHandle> {
        self.texture_cache_by_filename.get(path)
    }

    pub fn cache_model_with_path(&mut self, path: &PathBuf, handle: &ModelHandle) {
        self.model_cache_by_filename.insert(path.clone(), handle.clone());
    }

    pub fn cache_texture_with_path(&mut self, path: &PathBuf, handle: &TextureHandle) {
        self.texture_cache_by_filename.insert(path.clone(), handle.clone());
    }

    pub fn remove_model_with_path(&mut self, path: &PathBuf) {
        self.model_cache_by_filename.remove(path);
    }

    pub fn remove_texture_with_path(&mut self, path: &PathBuf) {
        self.texture_cache_by_filename.remove(path);
    }

    pub fn remove_model(&mut self, handle: &ModelHandle) {
        self.model_cache_by_filename.retain(|_, cached_handle| *cached_handle != *handle);
    }

    pub fn remove_texture(&mut self, handle: &TextureHandle) {
        self.texture_cache_by_filename.retain(|_, cached_handle| *cached_handle != *handle);
    }

}


pub struct AssetCache {
    pub textures: HashMap<TextureHandle, AssetResource<Texture>>,
    pub materials: HashMap<MaterialHandle, AssetResource<Material>>,
    pub meshes: HashMap<MeshHandle, AssetResource<Mesh>>,
    pub models: HashMap<ModelHandle, AssetResource<Model>>,
}

impl AssetCache {
    pub fn new() -> Self {
        Self {
            meshes: HashMap::new(),
            textures: HashMap::new(),
            materials: HashMap::new(),
            models: HashMap::new(),
        }
    }
}

impl AssetCache {

    pub fn init_mesh(&mut self, handle: MeshHandle, name: String) {
        self.meshes.insert(handle, AssetResource::Loading(name));
    }

    pub fn set_mesh_ready(&mut self, handle: MeshHandle, mesh: Mesh) {
        self.meshes.insert(handle, AssetResource::Ready(mesh));
    }

    pub fn init_texture(&mut self, handle: TextureHandle, name: String) {
        self.textures.insert(handle, AssetResource::Loading(name));
    }

    pub fn set_texture_ready(&mut self, handle: TextureHandle, texture: Texture) {
        self.textures.insert(handle, AssetResource::Ready(texture));
    }

    pub fn init_material(&mut self, handle: MaterialHandle, name: String) {
        self.materials.insert(handle, AssetResource::Loading(name));
    }

    pub fn set_material_ready(&mut self, handle: MaterialHandle, material: Material) {
        self.materials.insert(handle, AssetResource::Ready(material));
    }

    pub fn init_model(&mut self, handle: ModelHandle, filename: String) {
        self.models.insert(handle, AssetResource::Loading(filename));
    }

    pub fn set_model_ready(&mut self, handle: ModelHandle, model: Model) {
        self.models.insert(handle, AssetResource::Ready(model));
    }

}

impl AssetCache {

    pub fn remove_model(&mut self, handle: &ModelHandle) {
        self.models.remove(handle);
    }

    pub fn remove_texture(&mut self, handle: &TextureHandle) {
        self.textures.remove(handle);
    }

    pub fn remove_material(&mut self, handle: &MaterialHandle) {
        self.materials.remove(handle);
    }

    pub fn remove_mesh(&mut self, handle: &MeshHandle) {
        self.meshes.remove(handle);
    }

}

impl AssetCache {

    pub fn get_mesh(&self, handle: &MeshHandle) -> Option<&AssetResource<Mesh>> {
        self.meshes.get(handle)
    }

    pub fn get_ready_mesh(&self, handle: &MeshHandle) -> Option<&Mesh> {
        match self.meshes.get(handle)? {
            AssetResource::Ready(mesh) => Some(mesh),
            AssetResource::Loading(_) => None,
        }
    }

    pub fn is_mesh_loading(&self, handle: &MeshHandle) -> bool {
        self.meshes.contains_key(handle) && matches!(self.meshes.get(handle), Some(AssetResource::Loading(_)))
    }

    pub fn get_texture(&self, handle: &TextureHandle) -> Option<&Texture> {
        match self.textures.get(handle)? {
            AssetResource::Ready(texture) => Some(texture),
            AssetResource::Loading(_) => None,
        }
    }

    pub fn is_texture_loading(&self, handle: &TextureHandle) -> bool {
        self.textures.contains_key(handle) && matches!(self.textures.get(handle), Some(AssetResource::Loading(_)))
    }

    pub fn get_material(&self, handle: &MaterialHandle) -> Option<&AssetResource<Material>> {
        self.materials.get(handle)
    }

    pub fn get_ready_material(&self, handle: &MaterialHandle) -> Option<&Material> {
        match self.materials.get(handle)? {
            AssetResource::Ready(material) => Some(material),
            AssetResource::Loading(_) => None,
        }
    }

    pub fn is_material_loading(&self, handle: &MaterialHandle) -> bool {
        self.materials.contains_key(handle) && matches!(self.materials.get(handle), Some(AssetResource::Loading(_)))
    }

    pub fn get_model(&self, handle: &ModelHandle) -> Option<&Model> {
        match self.models.get(handle)? {
            AssetResource::Ready(model) => Some(model),
            AssetResource::Loading(_) => None,
        }
    }

    pub fn is_model_loading(&self, handle: &ModelHandle) -> bool {
        self.models.contains_key(handle) && matches!(self.models.get(handle), Some(AssetResource::Loading(_)))
    }

}

impl AssetCache {

    pub fn iter_all_models(&self) -> impl Iterator<Item = (&ModelHandle, &AssetResource<Model>)> {
        self.models.iter()
    }

    pub fn iter_all_meshes(&self) -> impl Iterator<Item = (&MeshHandle, &AssetResource<Mesh>)> {
        self.meshes.iter()
    }

    pub fn iter_all_materials(&self) -> impl Iterator<Item = (&MaterialHandle, &AssetResource<Material>)> {
        self.materials.iter()
    }

    pub fn iter_all_textures(&self) -> impl Iterator<Item = (&TextureHandle, &AssetResource<Texture>)> {
        self.textures.iter()
    }

    pub fn iter_ready_models(&self) -> impl Iterator<Item = (&ModelHandle, &Model)> {
        self.models.iter().filter_map(|(handle, model)| {
            match model {
                AssetResource::Ready(model) => Some((handle, model)),
                AssetResource::Loading(_) => None,
            }
        })
    }


    pub fn iter_ready_meshes(&self) -> impl Iterator<Item = (&MeshHandle, &Mesh)> {
        self.meshes.iter().filter_map(|(handle, mesh)| {
            match mesh {
                AssetResource::Ready(mesh) => Some((handle, mesh)),
                AssetResource::Loading(_) => None,
            }
        })
    }

    pub fn iter_ready_textures(&self) -> impl Iterator<Item = (&TextureHandle, &Texture)> {
        self.textures.iter().filter_map(|(handle, texture)| {
            match texture {
                AssetResource::Ready(texture) => Some((handle, texture)),
                AssetResource::Loading(_) => None,
            }
        })
    }

    pub fn iter_ready_materials(&self) -> impl Iterator<Item = (&MaterialHandle, &Material)> {
        self.materials.iter().filter_map(|(handle, material)| {
            match material {
                AssetResource::Ready(material) => Some((handle, material)),
                AssetResource::Loading(_) => None,
            }
        })
    }

}
