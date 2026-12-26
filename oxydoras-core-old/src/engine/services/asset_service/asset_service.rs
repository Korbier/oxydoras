use std::collections::HashSet;
use std::path::PathBuf;
use crate::engine::services::asset_service::asset_service_messages::{AssetLoadRequest, AssetLoadResult};
use crate::engine::services::asset_service::handles::{MaterialHandle, MeshHandle, ModelHandle, TextureHandle};
use std::sync::{mpsc, Arc, RwLock};
use tracing::{error, warn};
use crate::common::error::CoreError;
use crate::engine::services::asset_service::asset_cache::{AssetCache, AssetCacheByPath};
use crate::engine::services::asset_service::asset_loader::AssetLoader;
use crate::engine::services::asset_service::assets::mesh::Mesh;
use crate::engine::services::asset_service::assets::model::Model;
use crate::engine::services::asset_service::handle_provider::HandleProvider;

pub struct AssetDescription {
    pub(crate) mip_level_limit: u32,
}

impl Default for AssetDescription {
    fn default() -> Self {
        Self {
            mip_level_limit: 99,
        }
    }
}

pub struct AssetService {
    handle_provider: Arc<HandleProvider>,
    pub cache: AssetCache,
    pub cache_by_path: Arc<RwLock<AssetCacheByPath>>,
    request_sender: mpsc::Sender<AssetLoadRequest>,
    result_receiver: mpsc::Receiver<AssetLoadResult>,
    unloaded_models: HashSet<ModelHandle>,
    unloaded_meshes: HashSet<MeshHandle>,
    unloaded_materials: HashSet<MaterialHandle>,
    unloaded_textures: HashSet<TextureHandle>,
}

//Public
impl AssetService {

    pub fn new(description: &AssetDescription) -> Self {

        let (request_sender, request_receiver) = mpsc::channel();
        let (result_sender, result_receiver) = mpsc::channel();
        let handle_provider = Arc::new(HandleProvider::new());
        let cache_by_path = Arc::new(RwLock::new(AssetCacheByPath::new()));
        let loader_handle_provider = handle_provider.clone();
        let loader_cache_by_path = cache_by_path.clone();
        let mip_level_limit = description.mip_level_limit;

        std::thread::spawn(move || {
            while let Ok(request) = request_receiver.recv() {
                match request {
                    AssetLoadRequest::Model { path, filename, model_handle, } => {

                        let loaded = AssetLoader::load_model_worker(&loader_handle_provider, &loader_cache_by_path, &path, &filename, mip_level_limit);
                        let message = match loaded {
                            Ok(model) => AssetLoadResult::Model {
                                model_handle,
                                loaded_model: model,
                            },
                            Err(error) => {
                                error!("Failed to load model {}/{}: {}", path, filename, error);
                                AssetLoadResult::ModelFailed {
                                    model_handle,
                                    path,
                                    filename,
                                    error: error.to_string(),
                                }
                            }
                        };
                        if result_sender.send(message).is_err() {
                            // Le receveur (AssetService) a été détruit : plus personne pour lire
                            // les résultats, inutile de continuer le thread.
                            break;
                        }
                    }
                    AssetLoadRequest::Texture { path, filename, texture_handle, } => {
                        let loaded = AssetLoader::load_texture_worker(&path, &filename, mip_level_limit);
                        let message = match loaded {
                            Ok(texture) => AssetLoadResult::Texture {
                                texture_handle,
                                loaded_texture: texture,
                            },
                            Err(error) => {
                                error!("Failed to load texture {}/{}: {}", path, filename, error);
                                AssetLoadResult::TextureFailed {
                                    texture_handle,
                                    path,
                                    filename,
                                    error: error.to_string(),
                                }
                            }
                        };
                        if result_sender.send(message).is_err() {
                            // Le receveur (AssetService) a été détruit : plus personne pour lire
                            // les résultats, inutile de continuer le thread.
                            break;
                        }
                    }
                    AssetLoadRequest::Material { path, filename, material_handle, } => {
                        let loaded = AssetLoader::load_material_worker(&loader_handle_provider, &loader_cache_by_path, &path, &filename, mip_level_limit);
                        let message = match loaded {
                            Ok(material) => AssetLoadResult::Material {
                                material_handle,
                                loaded_material: material,
                            },
                            Err(error) => {
                                error!("Failed to load material {}/{}: {}", path, filename, error);
                                AssetLoadResult::MaterialFailed {
                                    material_handle,
                                    path,
                                    filename,
                                    error: error.to_string(),
                                }
                            }
                        };
                        if result_sender.send(message).is_err() {
                            break;
                        }
                    }
                    AssetLoadRequest::BinaryTexture {width, height, data, texture_handle,} => {
                        let loaded = AssetLoader::load_binary_texture_worker(width, height, data);
                        let message = match loaded {
                            Ok(texture) => AssetLoadResult::Texture {
                                texture_handle,
                                loaded_texture: texture,
                            },
                            Err(error) => {
                                error!("Failed to load texture : {}", error);
                                AssetLoadResult::BinaryTextureFailed {
                                    texture_handle,
                                     error: error.to_string(),
                                }
                            }
                        };
                        if result_sender.send(message).is_err() {
                            // Le receveur (AssetService) a été détruit : plus personne pour lire
                            // les résultats, inutile de continuer le thread.
                            break;
                        }
                    }
                }
            }
        });

        Self {
            handle_provider,
            cache: AssetCache::new(),
            cache_by_path,
            request_sender,
            result_receiver,
            unloaded_models: HashSet::new(),
            unloaded_meshes: HashSet::new(),
            unloaded_materials: HashSet::new(),
            unloaded_textures: HashSet::new(),
        }

    }

}

//Add asset
impl AssetService {

    /// Insère une texture binaire déjà entièrement décodée en mémoire (ex : l'atlas de police
    /// ImGui, généré en RAM par la bibliothèque elle-même) de façon synchrone, sans passer par le
    /// thread de chargement asynchrone. Contrairement à `request_binary_texture`, la ressource est
    /// immédiatement `Ready` : nécessaire quand l'appelant a besoin de la texture dès la première
    /// frame (sinon le `GpuResourceManager` reste bloqué sur `is_texture_loading` le temps de
    /// l'aller-retour avec le thread de chargement, ce qui laisse l'écran vide au démarrage).
    pub fn insert_binary_texture(&mut self, width: u32, height: u32, data: Vec<u8>) -> Result<TextureHandle, CoreError> {
        let handle = self.handle_provider.texture_handle();
        let texture = AssetLoader::load_binary_texture(width, height, data)?;
        self.cache.set_texture_ready(handle, texture);
        Ok(handle)
    }

    /// Insère un mesh CPU déjà construit en mémoire. Il est immédiatement disponible
    /// pour les demandes de ressources GPU du renderer.
    pub fn insert_mesh(&mut self, mesh: Mesh) -> MeshHandle {
        let handle = self.handle_provider.mesh_handle();
        self.cache.set_mesh_ready(handle, mesh);
        handle
    }

    /// Insère un modèle CPU déjà construit en mémoire. Ses meshes doivent être
    /// enregistrés dans l'AssetService avant l'insertion du modèle.
    pub fn insert_model(&mut self, model: Model) -> ModelHandle {
        let handle = self.handle_provider.model_handle();
        self.cache.set_model_ready(handle, model);
        handle
    }

}

//Unload CPU assets
impl AssetService {

    /// Retire les données CPU du modèle sans décharger ses meshes dépendants.
    /// Le déchargement GPU doit être demandé avant cet appel si ses métadonnées sont nécessaires.
    pub fn unload_model(&mut self, handle: &ModelHandle) -> Result<(), CoreError> {
        let mut cache_by_path = self.cache_by_path.write()
            .map_err(|_| CoreError::AssetServiceError)?;
        self.unloaded_models.insert(*handle);
        self.cache.remove_model(handle);
        cache_by_path.remove_model(handle);
        Ok(())
    }

    /// Retire les données CPU du mesh. Les matériaux et textures restent indépendants.
    pub fn unload_mesh(&mut self, handle: &MeshHandle) {
        self.unloaded_meshes.insert(*handle);
        self.cache.remove_mesh(handle);
    }

    /// Retire les données CPU du matériau sans décharger ses textures dépendantes.
    /// Le déchargement GPU doit être demandé avant cet appel si ses métadonnées sont nécessaires.
    pub fn unload_material(&mut self, handle: &MaterialHandle) -> Result<(), CoreError> {
        let mut cache_by_path = self.cache_by_path.write()
            .map_err(|_| CoreError::AssetServiceError)?;
        self.unloaded_materials.insert(*handle);
        self.cache.remove_material(handle);
        cache_by_path.remove_material(handle);
        Ok(())
    }

    /// Retire les données CPU de la texture. Les matériaux qui la référencent ne sont pas modifiés.
    pub fn unload_texture(&mut self, handle: &TextureHandle) -> Result<(), CoreError> {
        let mut cache_by_path = self.cache_by_path.write()
            .map_err(|_| CoreError::AssetServiceError)?;
        self.unloaded_textures.insert(*handle);
        self.cache.remove_texture(handle);
        cache_by_path.remove_texture(handle);
        Ok(())
    }

}

//Load asset from disk
impl AssetService {

    pub fn request_model(&mut self, path: &str, filename: &str,) -> Result<ModelHandle, CoreError> {

        let path_buf = PathBuf::from(path).join(filename);

        let handle = {

            let mut cache_by_path = self.cache_by_path.write()
                .map_err(|_| CoreError::AssetServiceError)?;

            if let Some(&handle) = cache_by_path.find_model_by_path(&path_buf) {
                warn!("Model {} is already loaded or is currently loading", path_buf.display());
                return Ok(handle);
            }

            let handle = self.handle_provider.model_handle();

            cache_by_path.cache_model_with_path(&path_buf, &handle);

            handle
        };

        self.cache.init_model(handle, path_buf.display().to_string());

        if self.request_sender.send(
            AssetLoadRequest::Model {
                path: path.to_string(),
                filename: filename.to_string(),
                model_handle: handle,
            }
        ).is_err() {
            // Le thread de chargement d'assets s'est arrêté (panic ou canal fermé) : on annule
            // l'entrée "Loading" fraîchement créée pour ne pas bloquer indéfiniment ce modèle.
            self.cache.remove_model(&handle);
            let mut cache_by_path = self.cache_by_path.write()
                .map_err(|_| CoreError::AssetServiceError)?;
            cache_by_path.remove_model_with_path(&path_buf);
            cache_by_path.remove_model(&handle);
            return Err(CoreError::AssetServiceError);
        }

        Ok(handle)

    }

    pub fn request_binary_texture(&mut self, width: u32, height: u32, data: Vec<u8>) -> Result<TextureHandle, CoreError> {

        let handle = self.handle_provider.texture_handle();

        self.cache.init_texture(handle, "binary_texture".to_string());

        if self.request_sender.send(
            AssetLoadRequest::BinaryTexture {
                width, height, data,
                texture_handle: handle,
            }
        ).is_err() {
            // Le thread de chargement d'assets s'est arrêté (panic ou canal fermé) : on annule
            // l'entrée "Loading" fraîchement créée pour ne pas bloquer indéfiniment ce modèle.
            self.cache.remove_texture(&handle);
            self.cache_by_path.write()
                .map_err(|_| CoreError::AssetServiceError)?
                .remove_texture(&handle);
            return Err(CoreError::AssetServiceError);
        }

        Ok(handle)

    }

    pub fn request_texture(&mut self, path: &str, filename: &str,) -> Result<TextureHandle, CoreError> {

        let path_buf = PathBuf::from(path).join(filename);

        let handle = {
            let mut cache_by_path = self.cache_by_path.write()
                .map_err(|_| CoreError::AssetServiceError)?;
            if let Some(&handle) = cache_by_path.find_texture_by_path(&path_buf) {
                warn!("Texture {} is already loaded or is currently loading", path_buf.display());
                return Ok(handle);
            }

            let handle = self.handle_provider.texture_handle();
            cache_by_path.cache_texture_with_path(&path_buf, &handle);
            handle
        };
        self.cache.init_texture(handle, filename.to_string());

        if self.request_sender.send(
            AssetLoadRequest::Texture {
                path: path.to_string(),
                filename: filename.to_string(),
                texture_handle: handle,
            }
        ).is_err() {
            // Le thread de chargement d'assets s'est arrêté (panic ou canal fermé) : on annule
            // l'entrée "Loading" fraîchement créée pour ne pas bloquer indéfiniment ce modèle.
            self.cache.remove_texture(&handle);
            let mut cache_by_path = self.cache_by_path.write()
                .map_err(|_| CoreError::AssetServiceError)?;
            cache_by_path.remove_texture_with_path(&path_buf);
            cache_by_path.remove_texture(&handle);
            return Err(CoreError::AssetServiceError);
        }

        Ok(handle)

    }

    pub fn request_material(&mut self, path: &str, filename: &str,) -> Result<MaterialHandle, CoreError> {

        let path_buf = PathBuf::from(path).join(filename);

        let handle = {
            let mut cache_by_path = self.cache_by_path.write()
                .map_err(|_| CoreError::AssetServiceError)?;
            if let Some(&handle) = cache_by_path.find_material_by_path(&path_buf) {
                warn!("Material {} is already loaded or is currently loading", path_buf.display());
                return Ok(handle);
            }

            let handle = self.handle_provider.material_handle();
            cache_by_path.cache_material_with_path(&path_buf, &handle);
            handle
        };
        self.cache.init_material(handle, filename.to_string());

        if self.request_sender.send(
            AssetLoadRequest::Material {
                path: path.to_string(),
                filename: filename.to_string(),
                material_handle: handle,
            }
        ).is_err() {
            // Le thread de chargement d'assets s'est arrêté : on annule l'entrée "Loading".
            self.cache.remove_material(&handle);
            let mut cache_by_path = self.cache_by_path.write()
                .map_err(|_| CoreError::AssetServiceError)?;
            cache_by_path.remove_material_with_path(&path_buf);
            cache_by_path.remove_material(&handle);
            return Err(CoreError::AssetServiceError);
        }

        Ok(handle)

    }

    pub fn update(&mut self) {
        while let Ok(result) = self.result_receiver.try_recv()
        {
            match result {
                AssetLoadResult::Material {
                    material_handle,
                    loaded_material,
                } => {
                    for (handle, texture) in loaded_material.textures {
                        if !self.unloaded_textures.contains(&handle) {
                            self.cache.set_texture_ready(handle, texture);
                        }
                    }
                    if !self.unloaded_materials.contains(&material_handle) {
                        self.cache.set_material_ready(material_handle, loaded_material.material);
                    }
                }
                AssetLoadResult::MaterialFailed {
                    material_handle,
                    path,
                    filename,
                    error,
                } => {
                    warn!("Material {}/{} failed to load: {}", path, filename, error);
                    self.cache.remove_material(&material_handle);
                    match self.cache_by_path.write() {
                        Ok(mut cache_by_path) => cache_by_path.remove_material(&material_handle),
                        Err(_) => error!("Failed to lock asset path cache while removing failed material {material_handle}"),
                    }
                }
                AssetLoadResult::Model {
                    model_handle,
                    loaded_model,
                } => {
                    for (handle, texture) in loaded_model.textures {
                        if !self.unloaded_textures.contains(&handle) {
                            self.cache.set_texture_ready(handle, texture);
                        }
                    }
                    for (handle, material) in loaded_model.materials {
                        if !self.unloaded_materials.contains(&handle) {
                            self.cache.set_material_ready(handle, material);
                        }
                    }
                    for (handle, mesh) in loaded_model.meshes {
                        if !self.unloaded_meshes.contains(&handle) {
                            self.cache.set_mesh_ready(handle, mesh);
                        }
                    }
                    if !self.unloaded_models.contains(&model_handle) {
                        self.cache.set_model_ready(model_handle, loaded_model.model);
                    }
                }
                AssetLoadResult::ModelFailed {
                    model_handle,
                    path,
                    filename,
                    error,
                } => {
                    warn!("Model {}/{} failed to load: {}", path, filename, error);
                    self.cache.remove_model(&model_handle);
                    match self.cache_by_path.write() {
                        Ok(mut cache_by_path) => cache_by_path.remove_model(&model_handle),
                        Err(_) => error!("Failed to lock asset path cache while removing failed model {model_handle}"),
                    }
                }
                AssetLoadResult::Texture {
                    texture_handle,
                    loaded_texture,
                } => {
                    if !self.unloaded_textures.contains(&texture_handle) {
                        self.cache.set_texture_ready(texture_handle, loaded_texture.texture);
                    }
                }
                AssetLoadResult::TextureFailed {
                    texture_handle,
                    path,
                    filename,
                    error,
                } => {
                    warn!("Texture {}/{} failed to load: {}", path, filename, error);
                    self.cache.remove_texture(&texture_handle);
                    match self.cache_by_path.write() {
                        Ok(mut cache_by_path) => cache_by_path.remove_texture(&texture_handle),
                        Err(_) => error!("Failed to lock asset path cache while removing failed texture {texture_handle}"),
                    }
                }
                AssetLoadResult::BinaryTextureFailed {
                    texture_handle,
                    error,
                } => {
                    warn!("Texture failed to load: {}", error);
                    self.cache.remove_texture(&texture_handle);
                    match self.cache_by_path.write() {
                        Ok(mut cache_by_path) => cache_by_path.remove_texture(&texture_handle),
                        Err(_) => error!("Failed to lock asset path cache while removing failed binary texture {texture_handle}"),
                    }
                }
            }
        }

    }

}