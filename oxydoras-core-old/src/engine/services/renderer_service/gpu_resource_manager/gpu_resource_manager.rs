use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use tracing::{error, trace};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkBufferUsageFlags;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::image::gpu_texture::GpuTexture;
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::ManagedPipelineLayout;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use crate::common::error::CoreError;
use crate::engine::services::asset_service::asset_resource::AssetResource;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::engine::services::asset_service::handles::{MaterialHandle, MeshHandle, TextureHandle};
use crate::engine::services::asset_service::assets::material::{MaterialProperty, MaterialPropertyType};
use crate::engine::services::asset_service::assets::texture::TextureSource;
use crate::engine::services::renderer_service::gpu_resource_manager::bindless_registry::{BindlessRegistry, BindlessResource};
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource::{DrawResources, GpuMaterial, GpuMaterialProperty, GpuMaterialTexture, GpuMesh, GpuResource, TextureLoadingState, TextureUsage};
use crate::engine::services::renderer_service::gpu_resource_manager::upload_context::UploadContext;

const ROWS_PER_CHUNK : u32 = 512;

#[derive(Debug)]
pub enum UploadRequest {
    Material(MaterialHandle),
    Mesh(MeshHandle),
    TextureInitiate(TextureHandle, TextureUsage),
    TextureChunk(TextureHandle)
}

#[derive(Debug)]
enum PendingGpuResource {
    Mesh(GpuMesh),
    Texture(BindlessResource<GpuTexture>),
    MaterialIndex(u32),
}

/// Ressource retirée du manager mais pas encore détruite : des frames en vol ou des uploads en cours
/// peuvent encore la référencer.
#[derive(Debug)]
struct PendingDestruction {
    frames_left: u32,
    upload_cutoff: u64,
    resource: PendingGpuResource,
}

#[derive(Debug)]
pub struct GpuResourceManager {

    context: Arc<VulkanContext>,

    bindless_registry: BindlessRegistry,
    upload_context: UploadContext,

    gpu_meshes: HashMap<MeshHandle, GpuResource<GpuMesh>>,
    gpu_textures: HashMap<TextureHandle, GpuResource<BindlessResource<GpuTexture>>>,
    gpu_materials: HashMap<MaterialHandle, GpuResource<BindlessResource<GpuMaterial>>>,

    upload_queue: VecDeque<UploadRequest>,
    pending_destructions: Vec<PendingDestruction>,

}

impl GpuResourceManager {

    pub fn new(vulkan_context: Arc<VulkanContext>) -> Result<Self, CoreError> {

        Ok(Self {
            context: vulkan_context.clone(),
            bindless_registry: BindlessRegistry::new(vulkan_context.clone())?,
            upload_context: UploadContext::new(vulkan_context.clone())?,
            gpu_meshes: HashMap::new(),
            gpu_textures: HashMap::new(),
            gpu_materials: HashMap::new(),
            upload_queue: VecDeque::new(),
            pending_destructions: Vec::new(),
        })

    }

    pub fn destroy(&self) {

        self.upload_context.destroy();

        self.pending_destructions.iter().for_each(|pending| {
            match &pending.resource {
                PendingGpuResource::Mesh(gpu_mesh) => {
                    gpu_mesh.index_buffer.destroy(self.context.vulkan(), self.context.device());
                    gpu_mesh.vertex_buffer.destroy(self.context.vulkan(), self.context.device());
                }
                PendingGpuResource::Texture(texture) => texture.resource.destroy(self.context.clone()),
                PendingGpuResource::MaterialIndex(_) => {}
            }
        });

        self.gpu_meshes.iter().for_each(|(_, gpu_mesh)| {
            if let GpuResource::Ready(gpu_mesh) = gpu_mesh {
                gpu_mesh.index_buffer.destroy(self.context.vulkan(), self.context.device());
                gpu_mesh.vertex_buffer.destroy(self.context.vulkan(), self.context.device());
            }
        });

        self.gpu_textures.iter().for_each(|(_, gpu_texture)| {
            match gpu_texture {
                GpuResource::Ready(gpu_texture) => {
                    gpu_texture.resource.destroy(self.context.clone());
                }
                GpuResource::Loading(state) => {
                    state.resource.resource.destroy(self.context.clone());
                }
                _ => {}
            }
        });

        self.bindless_registry.destroy();

    }

}

impl GpuResourceManager {

    pub fn textures(&self) -> &HashMap<TextureHandle, GpuResource<BindlessResource<GpuTexture>>> {
        &self.gpu_textures
    }

    pub fn materials(&self) -> &HashMap<MaterialHandle, GpuResource<BindlessResource<GpuMaterial>>> {
        &self.gpu_materials
    }

    pub fn meshes(&self) -> &HashMap<MeshHandle, GpuResource<GpuMesh>> {
        &self.gpu_meshes
    }

    pub fn count_meshes(&self) -> usize {
        self.gpu_meshes.len()
    }

    pub fn count_textures(&self) -> usize {
        self.gpu_textures.len()
    }


    pub fn ready_mesh(&self, handle: &MeshHandle) -> Option<&GpuMesh> {
        self.gpu_meshes.get(handle)?.ready()
    }

    pub fn mesh(&self, handle: &MeshHandle) -> Option<&GpuResource<GpuMesh>> {
        self.gpu_meshes.get(handle)
    }

    pub fn ready_material(&self, handle: &MaterialHandle) -> Option<&BindlessResource<GpuMaterial>> {
        self.gpu_materials.get(handle)?.ready()
    }

    pub fn material(&self, handle: &MaterialHandle) -> Option<&GpuResource<BindlessResource<GpuMaterial>>> {
        self.gpu_materials.get(handle)
    }

    pub fn ready_texture(&self, handle: &TextureHandle) -> Option<&BindlessResource<GpuTexture>> {
        self.gpu_textures.get(handle)?.ready()
    }

    pub fn texture(&self, handle: &TextureHandle) -> Option<&GpuResource<BindlessResource<GpuTexture>>> {
        self.gpu_textures.get(handle)
    }

    pub fn draw_resources(&self, asset_service: &AssetService, mesh_handle: &MeshHandle,) -> Option<DrawResources<'_>> {

        let cpu_mesh = asset_service.cache.get_ready_mesh(mesh_handle)?;
        self.draw_resources_with_material(mesh_handle, cpu_mesh.material_handle.as_ref()?)

    }

    pub fn draw_resources_with_material(&self, mesh_handle: &MeshHandle, material_handle: &MaterialHandle) -> Option<DrawResources<'_>> {
        let mesh = self.ready_mesh(mesh_handle)?;
        let material = self.ready_material(material_handle)?;
        Some(DrawResources {
            mesh,
            material_index: material.handle.index,
        })

    }

    pub fn draw_resources_with_material_override(&self, mesh_handle: &MeshHandle, material_handle: MaterialHandle) -> Option<DrawResources<'_>> {
        self.draw_resources_with_material(mesh_handle, &material_handle)
    }

}

impl GpuResourceManager {

    pub fn bind(&self, command_buffer: &ManagedCommandBuffer, pipeline_layout: &ManagedPipelineLayout, set_index: u32,) {
        self.bindless_registry.bind(command_buffer, pipeline_layout, set_index);
    }

    pub fn layout(&self) -> &DescriptorSetLayout {
        self.bindless_registry.descriptor_set.descriptor_set_layout()
    }

}

impl GpuResourceManager {

    /// Décharge un mesh du GPU et ses dépendances qui ne sont plus utilisées.
    pub fn unload_mesh(&mut self, asset_service: &AssetService, handle: &MeshHandle) -> bool {
        let material_handle = asset_service.cache
            .get_ready_mesh(handle)
            .and_then(|mesh| mesh.material_handle);
        if !self.remove_gpu_mesh(handle) {
            return false;
        }
        trace!("Mesh unloaded => Cpu handle={:?}", handle);
        if let Some(material_handle) = material_handle
            && !self.has_active_mesh_using_material(asset_service, &material_handle)
        {
            self.unload_material(asset_service, &material_handle);
        }
        true
    }

    /// Décharge une texture et invalide les matériaux GPU qui la référencent.
    pub fn unload_texture(&mut self, asset_service: &AssetService, handle: &TextureHandle) -> bool {
        let material_handles = asset_service.cache.iter_all_materials()
            .filter_map(|(material_handle, resource)| match resource {
                AssetResource::Ready(material) if material.properties.values().any(|property| {
                    matches!(property, MaterialPropertyType::Texture(texture_handle) if texture_handle == handle)
                }) => Some(*material_handle),
                _ => None,
            })
            .filter(|material_handle| self.gpu_materials.contains_key(material_handle))
            .collect::<Vec<_>>();
        let had_dependents = !material_handles.is_empty();

        let mut candidate_textures = HashSet::from([*handle]);
        for material_handle in material_handles {
            candidate_textures.extend(Self::material_texture_handles(asset_service, &material_handle));
            self.remove_gpu_material(&material_handle);
        }

        let texture_was_loaded = self.gpu_textures.contains_key(handle);
        for texture_handle in candidate_textures {
            if !self.has_active_material_using_texture(asset_service, &texture_handle) {
                self.remove_gpu_texture(&texture_handle);
            }
        }

        if !texture_was_loaded && !had_dependents {
            return false;
        }
        trace!("Texture unloaded => Cpu handle={:?}", handle);
        true
    }

    /// Décharge un matériau et les textures dont il dépend. Son index bindless n'est réutilisable
    /// qu'après les frames en vol.
    pub fn unload_material(&mut self, asset_service: &AssetService, handle: &MaterialHandle) -> bool {
        let texture_handles = Self::material_texture_handles(asset_service, handle);
        if !self.remove_gpu_material(handle) {
            return false;
        }
        trace!("Material unloaded => Cpu handle={:?}", handle);
        for texture_handle in texture_handles {
            if !self.has_active_material_using_texture(asset_service, &texture_handle) {
                self.remove_gpu_texture(&texture_handle);
            }
        }
        true
    }

    fn material_texture_handles(asset_service: &AssetService, handle: &MaterialHandle) -> HashSet<TextureHandle> {
        asset_service.cache.get_ready_material(handle)
            .map(|material| {
                material.properties.values()
                    .filter_map(|property| match property {
                        MaterialPropertyType::Texture(texture_handle) => Some(*texture_handle),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn has_active_mesh_using_material(&self, asset_service: &AssetService, material_handle: &MaterialHandle) -> bool {
        self.gpu_meshes.iter().any(|(mesh_handle, resource)| {
            !matches!(resource, GpuResource::Failed | GpuResource::Missing)
                && asset_service.cache.get_ready_mesh(mesh_handle)
                    .and_then(|mesh| mesh.material_handle)
                    == Some(*material_handle)
        })
    }

    fn has_active_material_using_texture(&self, asset_service: &AssetService, texture_handle: &TextureHandle) -> bool {
        self.gpu_materials.iter().any(|(material_handle, resource)| {
            !matches!(resource, GpuResource::Failed | GpuResource::Missing)
                && Self::material_texture_handles(asset_service, material_handle).contains(texture_handle)
        })
    }

    fn remove_gpu_mesh(&mut self, handle: &MeshHandle) -> bool {
        let Some(resource) = self.gpu_meshes.remove(handle) else {
            return false;
        };
        self.upload_queue.retain(|request| !matches!(request, UploadRequest::Mesh(queued) if queued == handle));
        if let GpuResource::Ready(gpu_mesh) = resource {
            self.defer_destruction(PendingGpuResource::Mesh(gpu_mesh));
        }
        true
    }

    fn remove_gpu_material(&mut self, handle: &MaterialHandle) -> bool {
        let Some(resource) = self.gpu_materials.remove(handle) else {
            return false;
        };
        self.upload_queue.retain(|request| !matches!(request, UploadRequest::Material(queued) if queued == handle));
        if let GpuResource::Ready(material) = resource {
            self.defer_destruction(PendingGpuResource::MaterialIndex(material.handle.index));
        }
        true
    }

    fn remove_gpu_texture(&mut self, handle: &TextureHandle) -> bool {
        let Some(resource) = self.gpu_textures.remove(handle) else {
            return false;
        };
        self.upload_queue.retain(|request| !matches!(request,
            UploadRequest::TextureInitiate(queued, _) | UploadRequest::TextureChunk(queued) if queued == handle));
        match resource {
            GpuResource::Ready(texture) => self.defer_destruction(PendingGpuResource::Texture(texture)),
            GpuResource::Loading(state) => self.defer_destruction(PendingGpuResource::Texture(state.resource)),
            _ => {}
        }
        true
    }

    fn defer_destruction(&mut self, resource: PendingGpuResource) {
        self.pending_destructions.push(PendingDestruction {
            frames_left: self.context.frames_in_flight() + 1,
            upload_cutoff: self.upload_context.batch_cursor(),
            resource,
        });
    }

    fn collect_garbage(&mut self) -> Result<(), CoreError> {

        if self.pending_destructions.is_empty() {
            return Ok(());
        }

        self.upload_context.collect_completed()?;

        for pending in &mut self.pending_destructions {
            pending.frames_left = pending.frames_left.saturating_sub(1);
        }

        let pending_destructions = std::mem::take(&mut self.pending_destructions);
        for pending in pending_destructions {
            if pending.frames_left > 0 || self.upload_context.has_uploads_pending_before(pending.upload_cutoff) {
                self.pending_destructions.push(pending);
                continue;
            }
            match pending.resource {
                PendingGpuResource::Mesh(gpu_mesh) => {
                    gpu_mesh.index_buffer.destroy(self.context.vulkan(), self.context.device());
                    gpu_mesh.vertex_buffer.destroy(self.context.vulkan(), self.context.device());
                }
                PendingGpuResource::Texture(texture) => {
                    texture.resource.destroy(self.context.clone());
                    self.bindless_registry.release_texture_index(texture.handle.index);
                }
                PendingGpuResource::MaterialIndex(index) => {
                    self.bindless_registry.release_material_index(index);
                }
            }
        }

        Ok(())

    }

}

impl GpuResourceManager {

    pub fn request_mesh(&mut self, handle: MeshHandle) {
        match self.gpu_meshes.get(&handle) {
            Some(GpuResource::Ready(_)) | Some(GpuResource::Queued) | Some(GpuResource::Loading(_)) => {}
            _ => {
                self.gpu_meshes.insert(handle.clone(), GpuResource::Queued);
                self.upload_queue.push_back(UploadRequest::Mesh(handle));
            }
        }
    }

    pub fn request_texture(&mut self, handle: TextureHandle, usage: TextureUsage) {
        match self.gpu_textures.get(&handle) {
            Some(GpuResource::Ready(_)) | Some(GpuResource::Queued) | Some(GpuResource::Loading(_)) => {}
            _ => {
                self.gpu_textures.insert(handle.clone(), GpuResource::Queued);
                self.upload_queue.push_back(UploadRequest::TextureInitiate(handle, usage));
            }
        }
    }

    pub fn request_material(&mut self, handle: MaterialHandle) {
        match self.gpu_materials.get(&handle) {
            Some(GpuResource::Ready(_)) | Some(GpuResource::Queued) | Some(GpuResource::Loading(_)) => {}
            _ => {
                self.gpu_materials.insert(handle.clone(), GpuResource::Queued);
                self.upload_queue.push_back(UploadRequest::Material(handle));
            }
        }
    }

    pub fn process_upload_queue(&mut self, asset_service: &AssetService, upload_budget: usize,) -> Result<(), CoreError> {

        self.collect_garbage()?;

        if self.upload_queue.is_empty() || upload_budget == 0 {
            self.upload_context.collect_completed()?;
            return Ok(());
        }

        if !self.upload_context.begin()? {
            return Ok(());
        }
        let mut uploads_count = 0;

        while uploads_count < upload_budget {

            let Some(request) =
                self.upload_queue.pop_front()
            else {
                break;
            };

            match request {
                UploadRequest::TextureInitiate(handle, usage) => {
                    match self.initiate_texture(asset_service, &handle, &usage) {
                        Ok(()) => uploads_count += 1,
                        Err(err) => {
                            self.gpu_textures.insert(handle.clone(), GpuResource::Failed);
                            error!(?handle, error = %err, "Texture GPU upload failed");
                            uploads_count += 1;
                        }
                    }
                }
                UploadRequest::TextureChunk(handle) => {
                    match self.copy_texture_chunk(asset_service, &handle) {
                        Ok(()) => uploads_count += 1,
                        Err(err) => {
                            error!(?handle, error = %err, "Texture mip upload failed");
                            if let Err(cleanup_error) = self.fail_texture_upload(&handle) {
                                error!(?handle, error = %cleanup_error, "Texture GPU cleanup after failed upload also failed");
                            }
                            uploads_count += 1;
                        }
                    }
                }
                UploadRequest::Material(handle) => {
                    match self.load_material(asset_service, &handle) {
                        Ok(()) => uploads_count += 1,
                        Err(err) => {
                            self.gpu_materials.insert(handle.clone(), GpuResource::Failed);
                            error!(?handle, error = %err, "Material GPU upload failed");
                            uploads_count += 1;
                        }
                    }
                }
                UploadRequest::Mesh(handle) => {
                    match self.load_mesh(asset_service, &handle) {
                        Ok(()) => uploads_count += 1,
                        Err(err) => {
                            self.gpu_meshes.insert(handle.clone(), GpuResource::Failed);
                            error!(?handle, error = %err, "Mesh GPU upload failed");
                            uploads_count += 1;
                        }
                    }
                }
            }
        }

        let commit_result = self.upload_context.commit();
        commit_result?;

        Ok(())

    }

    fn load_mesh(&mut self, asset_service: &AssetService, handle: &MeshHandle,) -> Result<(), CoreError> {

        let Some(cpu_mesh) = asset_service.cache.get_ready_mesh(handle) else {
            if asset_service.cache.is_mesh_loading(handle) {
                // Encore en cours de chargement côté CPU : ce n'est pas un échec, on retente au
                // prochain passage de la file d'upload sans marquer la ressource `Failed`.
                self.upload_queue.push_back(UploadRequest::Mesh(handle.clone()));
                return Ok(());
            }
            self.gpu_meshes.insert(handle.clone(), GpuResource::Failed,);
            return Err(CoreError::GenericError("Failed to load mesh: mesh not found".to_string()))
        };

        let (gpu_vertex_mesh, staging_vertex_buffer) = self.upload_context.create_buffer(&cpu_mesh.vertices,VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT,)?;
        let (gpu_index_mesh, staging_index_buffer) = match self.upload_context.create_buffer(&cpu_mesh.indices,VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT,) {
            Ok(resources) => resources,
            Err(err) => {
                gpu_vertex_mesh.destroy(self.context.vulkan(), self.context.device());
                return Err(err);
            }
        };

        self.upload_context.copy_buffer(
            staging_vertex_buffer,
            &gpu_vertex_mesh,
            VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT,
        );
        self.upload_context.copy_buffer(
            staging_index_buffer,
            &gpu_index_mesh,
            VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT,
        );

        let gpu_mesh = GpuMesh {
            vertex_buffer: gpu_vertex_mesh,
            index_buffer: gpu_index_mesh,
            vertex_count: cpu_mesh.vertices.len() as u32,
            index_count: cpu_mesh.indices.len() as u32,
        };

        trace!( "Mesh loaded => Cpu handle={:?}", handle);

        self.gpu_meshes.insert(handle.clone(), GpuResource::Ready(gpu_mesh),);

        if let Some(material_handle) = cpu_mesh.material_handle {
            self.request_material(material_handle,);
        }

        Ok(())

    }

    fn initiate_texture(&mut self, asset_service: &AssetService, handle: &TextureHandle, usage: &TextureUsage) -> Result<(), CoreError> {

        let Some(cpu_texture) = asset_service.cache.get_texture(handle)
        else {
            if asset_service.cache.is_texture_loading(handle) {
                // Encore en cours de chargement côté CPU : latence normale du chargement
                // asynchrone, pas un échec d'upload GPU. On remet la demande en file sans marquer
                // `Failed`, pour ne pas bloquer/pénaliser les autres ressources de la file.
                self.upload_queue.push_back(UploadRequest::TextureInitiate(handle.clone(), *usage));
                return Ok(());
            }
            self.gpu_textures.insert(handle.clone(), GpuResource::Failed,);
            return Err(CoreError::GenericError(format!("[GPU] Failed to load texture: texture not found in asset service {}", handle).to_string()))
        };

        let gpu_texture = self.upload_context.create_texture(cpu_texture, usage)?;
        let bindless_texture = self.bindless_registry.register_texture(gpu_texture);

        let total_rows = cpu_texture.size.height();

        self.gpu_textures.insert(
            handle.clone(),
            GpuResource::Loading(TextureLoadingState {
                resource: bindless_texture,
                current_mip: 0,
                total_mips: cpu_texture.mip_levels,
                completed_rows: 0,
                total_rows,
                rows_per_chunk: ROWS_PER_CHUNK,
            }),
        );

        self.upload_queue.push_back(UploadRequest::TextureChunk(handle.clone()));

        Ok(())

    }

    fn copy_texture_chunk(&mut self, asset_service: &AssetService, handle: &TextureHandle,) -> Result<(), CoreError> {

        let Some(cpu_texture) = asset_service.cache.get_texture(handle)
        else {
            return Err(CoreError::GenericError(format!("Texture {:?} not found", handle)));
        };

        let Some(GpuResource::Loading(mut state)) = self.gpu_textures.remove(handle)
        else {
            return Err(CoreError::GenericError(format!("Texture {:?} is not in Loading state", handle)));
        };

        let result = (|| {
            let mipmaps = match &cpu_texture.source {
                TextureSource::Uncompressed { pixels } => pixels,
                TextureSource::CompressedKtx2 { .. } => {
                    return Err(CoreError::GenericError(
                        "KTX2 mip streaming not implemented yet".to_string()
                    ));
                }
            };
            let source_data = mipmaps.get(state.current_mip as usize).ok_or_else(|| {
                CoreError::GenericError(format!("Texture {:?} is missing mip {}", handle, state.current_mip))
            })?;
            let mip_width = (cpu_texture.size.width() >> state.current_mip).max(1);
            let mip_height = (cpu_texture.size.height() >> state.current_mip).max(1);
            let start_row = state.completed_rows;
            if start_row >= mip_height {
                return Err(CoreError::GenericError(format!("Texture {:?} mip {} has no rows left to upload", handle, state.current_mip)));
            }
            let row_count = (mip_height - start_row).min(state.rows_per_chunk);
            let bytes_per_row = mip_width as usize * 4;
            let source_offset = start_row as usize * bytes_per_row;
            let source_length = row_count as usize * bytes_per_row;
            let source_end = source_offset + source_length;
            let chunk = source_data.get(source_offset..source_end).ok_or_else(|| {
                CoreError::GenericError(format!("Texture {:?} mip {} data is truncated", handle, state.current_mip))
            })?;

            self.upload_context.copy_texture_chunk(
                chunk,
                &state.resource.resource,
                state.current_mip,
                start_row,
                row_count,
                mip_width,
            )?;

            state.completed_rows += row_count;
            trace!("Texture {} mip={} rows=[{} / {}]", handle, state.current_mip, state.completed_rows, mip_height);

            if state.completed_rows >= mip_height {
                state.current_mip += 1;
                state.completed_rows = 0;
                trace!("Texture {} mip {} completed", handle, state.current_mip - 1);
            }

            Ok(state.current_mip >= state.total_mips)
        })();

        let texture_ready = match result {
            Ok(result) => result,
            Err(err) => {
                self.gpu_textures.insert(handle.clone(), GpuResource::Loading(state));
                return Err(err);
            }
        };

        if texture_ready {
            self.upload_context.finalize_texture_copy(&state.resource.resource)?;
            self.bindless_registry.activate_texture(&state.resource);
            self.gpu_textures.insert(handle.clone(), GpuResource::Ready(state.resource));
            trace!("Texture {} ready", handle);
        } else {
            self.gpu_textures.insert(handle.clone(), GpuResource::Loading(state));
            self.upload_queue.push_back(UploadRequest::TextureChunk(handle.clone()));
        }

        Ok(())

    }

    fn fail_texture_upload(&mut self, handle: &TextureHandle) -> Result<(), CoreError> {
        match self.gpu_textures.remove(handle) {
            Some(GpuResource::Loading(state)) => {
                self.upload_context.retire_texture(state.resource.resource)?;
                self.gpu_textures.insert(handle.clone(), GpuResource::Failed);
            }
            Some(resource) => {
                self.gpu_textures.insert(handle.clone(), resource);
            }
            None => {
                self.gpu_textures.insert(handle.clone(), GpuResource::Failed);
            }
        }
        Ok(())
    }

    fn load_material(&mut self, asset_service: &AssetService, material_handle: &MaterialHandle,) -> Result<(), CoreError> {

        let Some(material) = asset_service.cache.get_ready_material(material_handle)
        else {
            if asset_service.cache.is_material_loading(material_handle) {
                // Encore en cours de chargement côté CPU : pas un échec, on retente plus tard sans
                // marquer la ressource `Failed` ni bloquer le reste de la file d'upload.
                self.upload_queue.push_back(UploadRequest::Material(material_handle.clone()));
                return Ok(());
            }
            self.gpu_materials.insert( material_handle.clone(), GpuResource::Failed,);
            return Err(CoreError::GenericError("Failed to load material: material not found".to_string()))
        };

        let mut gpu_material = GpuMaterial::default();

        if let Some(texture_handle) = material.get_texture_property(&MaterialProperty::TEXTURE_ALBEDO) {
            if let Ok(texture_index) = self.resolve_texture_dependency(material_handle, texture_handle, TextureUsage::ColorTexture) {
                gpu_material.albedo_texture_index = texture_index;
                gpu_material.textures |= GpuMaterialTexture::ALBEDO.bits();
            } else {
                return Ok(());
            }
        }

        if let Some(texture_handle) = material.get_texture_property(&MaterialProperty::TEXTURE_EMISSIVE) {
            if let Ok(texture_index) = self.resolve_texture_dependency(material_handle, texture_handle, TextureUsage::ColorTexture) {
                gpu_material.emissive_texture_index = texture_index;
                gpu_material.textures |= GpuMaterialTexture::EMISSIVE.bits();
            } else {
                return Ok(());
            }
        }

        if let Some(texture_handle) = material.get_texture_property(&MaterialProperty::TEXTURE_NORMAL_MAP) {
            if let Ok(texture_index) = self.resolve_texture_dependency(material_handle, texture_handle, TextureUsage::DataTexture) {
                gpu_material.normal_map_texture_index = texture_index;
                gpu_material.textures |= GpuMaterialTexture::NORMAL_MAP.bits();
            } else {
                return Ok(());
            }
        }

        if let Some(texture_handle) = material.get_texture_property(&MaterialProperty::TEXTURE_METALLIC_ROUGHNESS_AO) {
            if let Ok(texture_index) = self.resolve_texture_dependency(material_handle, texture_handle, TextureUsage::DataTexture) {
                gpu_material.metallic_roughness_ao_texture_index = texture_index;
                gpu_material.textures |= GpuMaterialTexture::METALLIC_ROUGHNESS_AO.bits();
            } else {
                return Ok(());
            }
        }

        if let Some(color) = material.get_color_property(&MaterialProperty::COLOR_BASE) {
            gpu_material.base_color = color.to_array();
        }

        if let Some(color) = material.get_color_property(&MaterialProperty::COLOR_EMISSIVE_FACTOR) {
            gpu_material.emissive_factor_color = color.to_array();
        }

        if let Some(factor) = material.get_factor_property(&MaterialProperty::FACTOR_METALLIC) {
            gpu_material.metallic_factor = factor;
        }

        if let Some(factor) = material.get_factor_property(&MaterialProperty::FACTOR_ROUGHNESS) {
            gpu_material.roughness_factor = factor;
        }

        if let Some(factor) = material.get_factor_property(&MaterialProperty::FACTOR_OCCLUSION_STRENGTH) {
            gpu_material.occlusion_strength_factor = factor;
        }

        if let Some(factor) = material.get_factor_property(&MaterialProperty::FACTOR_ALPHA_CUTOFF) {
            gpu_material.alpha_cutoff_factor = factor;
        }

        if material.get_boolean_property(&MaterialProperty::BOOLEAN_ALPHA_MASK) == Some(true) {
            gpu_material.properties |= GpuMaterialProperty::ALPHA_MASK.bits();
        }

        if material.get_boolean_property(&MaterialProperty::BOOLEAN_ALPHA_BLEND) == Some(true) {
            gpu_material.properties |= GpuMaterialProperty::ALPHA_BLEND.bits();
        }

        let bindless_material = self.bindless_registry.register_material(gpu_material);

        trace!( "Material loaded => Cpu handle={:?}, bindless={:?}", material_handle, bindless_material.handle);
        self.gpu_materials.insert(material_handle.clone(), GpuResource::Ready(bindless_material),);

        Ok(())

    }

    fn resolve_texture_dependency(&mut self, material_handle: &MaterialHandle, texture_handle: TextureHandle, usage: TextureUsage ) -> Result<u32, ()> {
        match self.ready_texture(&texture_handle) {
            Some(texture) => {
                Ok(texture.handle.index)
            }
            None => {
                self.request_texture(texture_handle, usage);
                self.upload_queue.push_back(UploadRequest::Material(material_handle.clone()));
                Err(())
            }
        }
    }

}