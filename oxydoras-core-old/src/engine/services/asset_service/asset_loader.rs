use std::collections::HashMap;
use std::path::Path;
use std::sync::RwLock;
use std::time::Instant;
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use gltf::animation::util::ReadOutputs;
use gltf::material::AlphaMode;
use tracing::trace;
use crate::common::color::Color;
use crate::common::Dimension;
use crate::common::error::CoreError;
use crate::engine::services::asset_service::asset_cache::{AssetCacheByPath};
use crate::engine::services::asset_service::asset_service_messages::{LoadedMaterial, LoadedModel, LoadedTexture};
use crate::engine::services::asset_service::assets::material_file::MaterialFile;
use crate::engine::services::asset_service::handle_provider::HandleProvider;
use crate::engine::services::asset_service::handles::{MaterialHandle, TextureHandle};
use crate::engine::services::asset_service::assets::animation::{AnimationChannel, AnimationClip, AnimationInterpolation, AnimationValues};
use crate::engine::services::asset_service::assets::ktx2::Ktx2Header;
use crate::engine::services::asset_service::assets::material::{Material, MaterialProperty, MaterialPropertyType};
use crate::engine::services::asset_service::assets::mesh::{Mesh, Vertex};
use crate::engine::services::asset_service::assets::model::Model;
use crate::engine::services::asset_service::assets::node_tree::{ModelNode, NodeTree};
use crate::engine::services::asset_service::assets::skin::Skin;
use crate::engine::services::asset_service::assets::texture::{Texture, TextureFormat, TextureSource};

pub struct AssetLoader;

impl AssetLoader {

    /// Construit la chaîne de mipmaps à partir d'une image RGBA déjà décodée.
    ///
    /// Prend `current` en **propriété** (et non `&DynamicImage`) : l'appelant a déjà décodé l'image
    /// en RGBA8 pour connaître ses dimensions, et lui passer une référence forçait auparavant une
    /// **deuxième conversion `.to_rgba8()` complète** de l'image ici (le vrai coût, plus important
    /// que le clone par niveau). En recevant l'image déjà décodée, aucune conversion redondante
    /// n'a lieu.
    ///
    /// Le clone par niveau (`current.clone().into_raw()`) est également supprimé : le buffer réduit
    /// (`next`) est calculé par `resize(&current, ...)` *avant* de consommer `current` via
    /// `into_raw()` (qui déplace le `Vec<u8>` sans copie), donc chaque niveau ne coûte plus qu'une
    /// seule allocation (celle du niveau réduit suivant), au lieu de deux (le clone + le resize).
    fn create_mipmaps(mut current: image::RgbaImage, mip_level_limit: u32) -> Vec<Vec<u8>> {

        let mut mipmaps = Vec::new();

        loop {

            let width = current.width();
            let height = current.height();

            let is_last_level = (mipmaps.len() as u32 + 1) >= mip_level_limit || (width == 1 && height == 1);

            if is_last_level {
                mipmaps.push(current.into_raw());
                break;
            }

            let next_width = width.max(2) / 2;
            let next_height = height.max(2) / 2;

            let next = image::imageops::resize(
                &current,
                next_width,
                next_height,
                image::imageops::FilterType::Triangle,
            );

            mipmaps.push(current.into_raw());
            current = next;

        }

        mipmaps

    }

}

impl AssetLoader {

    fn collect_node_meshes(
        node: gltf::Node<'_>,
        mesh_instances: &mut Vec<(usize, Option<usize>)>,
    ) {
        if let Some(mesh) = node.mesh() {
            mesh_instances.push((mesh.index(), Some(node.index())));
        }

        for child in node.children() {
            Self::collect_node_meshes(child, mesh_instances);
        }
    }

    fn build_node_tree(gltf: &gltf::Gltf) -> NodeTree {

        let mut nodes: Vec<ModelNode> = gltf.nodes().map(|node| {
            let (translation, rotation, scale) = node.transform().decomposed();
            ModelNode {
                name: node.name().map(str::to_string),
                parent: None,
                children: node.children().map(|child| child.index()).collect(),
                translation: Vec3::from_array(translation),
                rotation: Quat::from_array(rotation),
                scale: Vec3::from_array(scale),
                meshes: Vec::new(),
                skin: node.skin().map(|skin| skin.index()),
            }
        }).collect();

        for index in 0..nodes.len() {
            for child in nodes[index].children.clone() {
                nodes[child].parent = Some(index);
            }
        }

        let roots = match gltf.default_scene().or_else(|| gltf.scenes().next()) {
            Some(scene) => scene.nodes().map(|node| node.index()).collect(),
            None => (0..nodes.len()).filter(|&index| nodes[index].parent.is_none()).collect(),
        };

        NodeTree { nodes, roots }

    }

    pub fn load_binary_texture(width: u32, height: u32, data: Vec<u8>) -> Result<Texture, CoreError> {

        let mut mips = Vec::new();
        mips.push(data);

        Ok(Texture {
            size: Dimension::new(width, height,),
            mip_levels: 1,
            format: TextureFormat::Rgba8,
            source: TextureSource::Uncompressed {
                pixels: mips
            },
            filename: None
        })

    }

    pub fn load_texture(texture_path: &Path, mip_level_limit: u32, ) -> Result<Texture, CoreError> {

        let extension = texture_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let texture = match extension.as_str() {
            "png" | "jpg" | "jpeg" => {
                let image = image::open(texture_path).map_err(|_| CoreError::AssetServiceError)?;
                let rgba = image.to_rgba8();
                let width = rgba.width();
                let height = rgba.height();
                // `.max(1)` : au moins 1 niveau de mip (l'image pleine résolution), mais respecte la
                // vraie limite demandée par l'appelant au lieu de la plafonner systématiquement à 1
                // (bug précédent : `.min(1)` désactivait de fait toutes les mipmaps pour PNG/JPG).
                // `rgba` est déplacée dans `create_mipmaps` : elle a déjà été décodée ci-dessus, ce
                // qui évite une deuxième conversion `.to_rgba8()` complète de l'image (T014).
                let mipmaps = AssetLoader::create_mipmaps(rgba, mip_level_limit.max(1));
                Texture {
                    size: Dimension::new(width, height,),
                    mip_levels: mipmaps.len() as u32,
                    format: TextureFormat::Rgba8,
                    source: TextureSource::Uncompressed{
                        pixels: mipmaps
                    },
                    filename: if let Some(filename) = texture_path.file_name() {
                        Some(filename.to_string_lossy().to_string())
                    } else {
                        None
                    }
                }
            }

            "ktx2" => {
                let data = std::fs::read(texture_path).map_err(|_| CoreError::AssetServiceError)?;
                let ktx2_header = Ktx2Header::from_bytes(&data)?;
                Texture {
                    size: Dimension::new(ktx2_header.pixel_width, ktx2_header.pixel_height),
                    mip_levels: ktx2_header.level_count.max(1),
                    format: TextureFormat::Etc1s, //Connu car compresse par nos outils dans un premier temps
                    source: TextureSource::CompressedKtx2 {
                        bytes: data
                    },
                    filename: if let Some(filename) = texture_path.file_name() {
                        Some(filename.to_string_lossy().to_string())
                    } else {
                        None
                    }
                }
            }

            _ => {
                return Err(CoreError::AssetServiceError);
            }
        };

        trace!("Texture loaded from {:?} with size {}x{} and {} mip levels", texture_path, texture.size.width(), texture.size.height(), texture.mip_levels);

        Ok(texture)
    }

    fn load_texture_if_needed(
        handle_provider: &HandleProvider,
        path_cache: &RwLock<AssetCacheByPath>,
        root_path: &Path,
        gltf_texture: &gltf::Texture,
        textures: &mut Vec<(TextureHandle, Texture)>,
        mip_level_limit: u32,
    ) -> Result<TextureHandle, CoreError> {

        let start = Instant::now();
        let image = gltf_texture.source();
        let uri = match image.source() {
            gltf::image::Source::Uri { uri, .. } => uri,
            gltf::image::Source::View { .. } => {
                return Err(CoreError::GenericError("No URI found".parse().unwrap()));
            }
        };

        let texture_path = root_path.join(uri);

        let texture_handle = Self::load_texture_by_path_if_needed(handle_provider, path_cache, &texture_path, textures, mip_level_limit)?;

        trace!(" . Texture {:?} loaded in {}", texture_path, start.elapsed().as_millis());

        Ok(texture_handle)

    }

    /// Charge la texture située à `texture_path` sauf si elle est déjà connue du cache par chemin
    /// (chargée ou en cours de chargement), auquel cas le handle existant est réutilisé.
    fn load_texture_by_path_if_needed(
        handle_provider: &HandleProvider,
        path_cache: &RwLock<AssetCacheByPath>,
        texture_path: &Path,
        textures: &mut Vec<(TextureHandle, Texture)>,
        mip_level_limit: u32,
    ) -> Result<TextureHandle, CoreError> {

        let texture_path = texture_path.to_path_buf();

        let cached_handle = path_cache.read()
            .map_err(|_| CoreError::AssetServiceError)?
            .find_texture_by_path(&texture_path)
            .copied();
        if let Some(handle) = cached_handle {
            return Ok(handle);
        }

        let texture = AssetLoader::load_texture(&texture_path, mip_level_limit)?;
        let mut cache_by_path = path_cache.write()
            .map_err(|_| CoreError::AssetServiceError)?;
        if let Some(handle) = cache_by_path.find_texture_by_path(&texture_path).copied() {
            return Ok(handle);
        }

        let texture_handle = handle_provider.texture_handle();
        cache_by_path.cache_texture_with_path(&texture_path, &texture_handle);
        drop(cache_by_path);

        textures.push((texture_handle, texture));

        Ok(texture_handle)

    }

    pub fn load_material_worker(handle_provider: &HandleProvider, path_cache: &RwLock<AssetCacheByPath>, path: &str, filename: &str, mip_level_limit: u32) -> Result<LoadedMaterial, CoreError> {

        trace!("loading material {}/{}", path, filename);
        let start = Instant::now();

        let material_path = Path::new(path).join(filename);
        let content = std::fs::read_to_string(&material_path)
            .map_err(|e| CoreError::GenericError(format!("[Material] impossible de lire '{}': {}", material_path.display(), e)))?;
        let file: MaterialFile = toml::from_str(&content)
            .map_err(|e| CoreError::GenericError(format!("[Material] fichier invalide '{}': {}", material_path.display(), e)))?;

        // Les chemins de textures sont relatifs au dossier contenant le fichier de matériau.
        let root_path = material_path.parent().unwrap_or(Path::new(""));

        let name = file.info.and_then(|info| info.name)
            .unwrap_or_else(|| material_path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        let mut material = Material::with_name(0, name);
        let mut loaded_textures = Vec::new();

        let slots = [
            (&file.textures.albedo, MaterialProperty::TEXTURE_ALBEDO),
            (&file.textures.normal, MaterialProperty::TEXTURE_NORMAL_MAP),
            (&file.textures.emissive, MaterialProperty::TEXTURE_EMISSIVE),
        ];

        for (texture_file, property) in slots {
            if let Some(texture_file) = texture_file {
                let handle = Self::load_texture_by_path_if_needed(handle_provider, path_cache, &root_path.join(texture_file), &mut loaded_textures, mip_level_limit)?;
                material.property(property, MaterialPropertyType::Texture(handle));
            }
        }

        let textures = &file.textures;
        if textures.ao.is_some() || textures.roughness.is_some() || textures.metallic.is_some() {
            // Les cartes sources sont en niveaux de gris : le canal R suffit.
            let texture = Self::build_orm_texture(
                root_path,
                textures.ao.as_deref().map(|file| (file, 0)),
                textures.roughness.as_deref().map(|file| (file, 0)),
                textures.metallic.as_deref().map(|file| (file, 0)),
                mip_level_limit,
            )?;
            let handle = handle_provider.texture_handle();
            loaded_textures.push((handle, texture));
            material.property(MaterialProperty::TEXTURE_METALLIC_ROUGHNESS_AO, MaterialPropertyType::Texture(handle));
            if textures.ao.is_some() {
                material.property(MaterialProperty::FACTOR_OCCLUSION_STRENGTH, MaterialPropertyType::Factor(1.0));
            }
        }

        trace!("Material fully loaded in {}", start.elapsed().as_millis());

        Ok(LoadedMaterial {
            textures: loaded_textures,
            material,
        })

    }

    pub fn load_model_worker(handle_provider: &HandleProvider, path_cache: &RwLock<AssetCacheByPath>, path: &str, filename: &str, mim_level_limit: u32) -> Result<LoadedModel, CoreError> {

        trace!("loading model {}/{}", path, filename);
        let start = Instant::now();

        let gltf_path = Path::new(path).join(filename);

        let gltf = gltf::Gltf::open(&gltf_path).map_err(CoreError::GltfError)?;
        let root_path = gltf_path.parent().unwrap();

        let mut buffers = Vec::new();

        let mut loaded_textures = Vec::new();
        let mut loaded_materials = Vec::new();
        let mut loaded_meshes = Vec::new();

        let mut material_cache: HashMap<usize, MaterialHandle> = HashMap::new();

        trace!("model open {}/{}", path, filename);

        for buffer in gltf.buffers() {
            match buffer.source() {
                gltf::buffer::Source::Uri(uri) => {
                    let data = std::fs::read(root_path.join(uri)).map_err(|_| CoreError::AssetServiceError)?;
                    buffers.push(gltf::buffer::Data(data));
                }
                gltf::buffer::Source::Bin => {
                    return Err(CoreError::AssetServiceError);
                }
            }
        }

        let mut mesh_instances = Vec::new();
        if let Some(scene) = gltf.default_scene().or_else(|| gltf.scenes().next()) {
            for node in scene.nodes() {
                Self::collect_node_meshes(node, &mut mesh_instances);
            }
        } else {
            mesh_instances.extend(gltf.meshes().map(|mesh| (mesh.index(), None)));
        }

        let mut meshes = Vec::with_capacity(mesh_instances.len());

        trace!(" . Vertices loaded in {}", start.elapsed().as_millis());
        let start = Instant::now();

        for gltf_material in gltf.materials() {

            let material_index = gltf_material.index().unwrap_or(0);

            if material_cache.contains_key(&material_index) {
                continue;
            }

            let mut material: Material = {
                if let Some(name) = gltf_material.name() {
                    Material::with_name(gltf_material.index().unwrap_or(0), name.to_string())
                } else {
                    Material::new(gltf_material.index().unwrap_or(0))
                }
            } ;

            material.property(MaterialProperty::COLOR_BASE, MaterialPropertyType::Color(Color::from_array(gltf_material.pbr_metallic_roughness().base_color_factor())));
            material.property(MaterialProperty::FACTOR_METALLIC, MaterialPropertyType::Factor(gltf_material.pbr_metallic_roughness().metallic_factor()));
            material.property(MaterialProperty::FACTOR_ROUGHNESS, MaterialPropertyType::Factor(gltf_material.pbr_metallic_roughness().roughness_factor()));
            material.property(MaterialProperty::COLOR_EMISSIVE_FACTOR, MaterialPropertyType::Color(Color::from_array_3(gltf_material.emissive_factor())));

            if gltf_material.alpha_mode() == AlphaMode::Mask {
                material.property(MaterialProperty::FACTOR_ALPHA_CUTOFF, MaterialPropertyType::Factor(gltf_material.alpha_cutoff().unwrap_or(0.5)));
                material.property(MaterialProperty::BOOLEAN_ALPHA_MASK, MaterialPropertyType::Boolean(true));
            } else if gltf_material.alpha_mode() == AlphaMode::Blend {
                material.property(MaterialProperty::BOOLEAN_ALPHA_BLEND, MaterialPropertyType::Boolean(true));
            }

            if let Some(info) = gltf_material.pbr_metallic_roughness().base_color_texture() {
                let handle = AssetLoader::load_texture_if_needed(&handle_provider, path_cache, root_path, &info.texture(), &mut loaded_textures, mim_level_limit)?;
                material.property(MaterialProperty::TEXTURE_ALBEDO, MaterialPropertyType::Texture(handle));
            }

            if let Some(info) = gltf_material.emissive_texture() {
                let handle = AssetLoader::load_texture_if_needed(&handle_provider, path_cache, root_path, &info.texture(),&mut loaded_textures, mim_level_limit)?;
                material.property(MaterialProperty::TEXTURE_EMISSIVE, MaterialPropertyType::Texture(handle));
            }

            if let Some(info) = gltf_material.normal_texture() {
                let handle = AssetLoader::load_texture_if_needed(&handle_provider, path_cache, root_path, &info.texture(),&mut loaded_textures, mim_level_limit)?;
                material.property(MaterialProperty::TEXTURE_NORMAL_MAP, MaterialPropertyType::Texture(handle));
            }

            // Une seule texture ORM : occlusion (R), roughness (G), metallic (B). Si glTF référence
            // deux images différentes, elles sont fusionnées ; sinon l'image est partagée telle quelle.
            let metallic_roughness_info = gltf_material.pbr_metallic_roughness().metallic_roughness_texture();
            let occlusion_info = gltf_material.occlusion_texture();
            match (&metallic_roughness_info, &occlusion_info) {
                (Some(mr), Some(occ)) if mr.texture().source().index() != occ.texture().source().index() => {
                    let mr_uri = Self::texture_uri(&mr.texture())?;
                    let occ_uri = Self::texture_uri(&occ.texture())?;
                    let texture = Self::build_orm_texture(root_path, Some((&occ_uri, 0)), Some((&mr_uri, 1)), Some((&mr_uri, 2)), mim_level_limit)?;
                    let handle = handle_provider.texture_handle();
                    loaded_textures.push((handle, texture));
                    material.property(MaterialProperty::TEXTURE_METALLIC_ROUGHNESS_AO, MaterialPropertyType::Texture(handle));
                }
                (Some(mr), _) => {
                    let handle = AssetLoader::load_texture_if_needed(&handle_provider, path_cache, root_path, &mr.texture(),&mut loaded_textures, mim_level_limit)?;
                    material.property(MaterialProperty::TEXTURE_METALLIC_ROUGHNESS_AO, MaterialPropertyType::Texture(handle));
                }
                (None, Some(occ)) => {
                    let occ_uri = Self::texture_uri(&occ.texture())?;
                    let texture = Self::build_orm_texture(root_path, Some((&occ_uri, 0)), None, None, mim_level_limit)?;
                    let handle = handle_provider.texture_handle();
                    loaded_textures.push((handle, texture));
                    material.property(MaterialProperty::TEXTURE_METALLIC_ROUGHNESS_AO, MaterialPropertyType::Texture(handle));
                }
                (None, None) => {}
            }

            if let Some(info) = &occlusion_info {
                material.property(MaterialProperty::FACTOR_OCCLUSION_STRENGTH, MaterialPropertyType::Factor(info.strength()));
            }

            let material_handle = handle_provider.material_handle();
            loaded_materials.push((material_handle, material));
            material_cache.insert(gltf_material.index().unwrap_or(0), material_handle);

        }

        trace!(" . Materials loaded in {}", start.elapsed().as_millis());
        let start = Instant::now();

        let mut node_tree = Self::build_node_tree(&gltf);

        for (mesh_index, node_index) in mesh_instances {
            let document = gltf
                .meshes()
                .nth(mesh_index)
                .ok_or(CoreError::AssetServiceError)?;

            for primitive in document.primitives() {

                let reader = primitive.reader(|b| Some(&buffers[b.index()]));

                let positions: Vec<_> = reader.read_positions().unwrap().collect();
                let imported_normals: Option<Vec<_>> = reader.read_normals().map(Iterator::collect);
                let tex_coords: Option<Vec<_>> = reader.read_tex_coords(0).map(|iter| iter.into_f32().collect());
                let indices: Vec<u32> = reader.read_indices().map(|i| i.into_u32().collect()).unwrap_or_else(|| {(0..positions.len() as u32).collect()});
                let imported_tangents: Option<Vec<_>> = reader.read_tangents().map(Iterator::collect);
                let joints: Option<Vec<[u16; 4]>> = reader.read_joints(0).map(|joints| joints.into_u16().collect());
                let weights: Option<Vec<[f32; 4]>> = reader.read_weights(0).map(|weights| weights.into_f32().collect());
                let normals = imported_normals.unwrap_or_else(|| {
                    AssetLoader::compute_normals(&positions, &indices, primitive.mode())
                });

                let generated_tangents =
                    if imported_tangents.is_none() {
                        tex_coords.as_ref().map(|uvs| AssetLoader::compute_tangents(&positions, uvs, &indices,))
                    } else {
                        None
                    };

                let vertices: Vec<Vertex> =
                    positions
                        .iter()
                        .enumerate()
                        .map(|(i, &position)| {
                            let uv = tex_coords.as_ref().map(|tc| tc[i]).unwrap_or([0.0, 0.0]);
                            let normal = Vec3::from(normals[i]).normalize_or_zero();
                            let tangent = if let Some(ref tangents) = imported_tangents {
                                tangents[i]
                            } else if let Some(ref tangents) = generated_tangents {
                                let t = tangents[i];
                                [t[0], t[1], t[2], 1.0]
                            } else {
                                // fallback si aucun UV
                                let t = AssetLoader::fallback_tangent(normal);
                                [t.x, t.y, t.z, 1.0]
                            };
                            let vertex = Vertex::from_slice(position, uv, normal.to_array(), tangent,);
                            match (&joints, &weights) {
                                (Some(joints), Some(weights)) => {
                                    // Les poids doivent sommer à 1 ; on corrige les imprécisions de quantification.
                                    let sum: f32 = weights[i].iter().sum();
                                    let weights = if sum > 0.0 { weights[i].map(|weight| weight / sum) } else { weights[i] };
                                    vertex.with_skin(joints[i], weights)
                                }
                                _ => vertex,
                            }
                        })
                        .collect();

                let mut mesh = Mesh::default().with_vertices_vec(vertices).with_indices_vec(indices);

                if let Some(material_handle) = material_cache.get(&primitive.material().index().unwrap_or(0)) {
                    mesh = mesh.with_material_index(material_handle.clone());
                }

                let handle = handle_provider.mesh_handle();
                meshes.push(handle);
                if let Some(node_index) = node_index {
                    node_tree.nodes[node_index].meshes.push(handle);
                }
                loaded_meshes.push((handle, mesh));

            }

        }

        trace!("Model fully loaded in {}", start.elapsed().as_millis());

        let animations = Self::load_animations(&gltf, &buffers)?;
        for animation in &animations {
            trace!(" . Animation {:?}: {} channels, {}s", animation.name, animation.channels.len(), animation.duration);
        }

        let skins = Self::load_skins(&gltf, &buffers)?;
        for skin in &skins {
            trace!(" . Skin {:?}: {} joints", skin.name, skin.joints.len());
        }

        Ok(
            LoadedModel {
                textures: loaded_textures,
                materials: loaded_materials,
                meshes: loaded_meshes,
                model: Model::with_filename(meshes, gltf_path.to_string_lossy().to_string()).with_animations(animations).with_skins(skins).with_node_tree(node_tree)
            }
        )

    }

    fn load_skins(gltf: &gltf::Gltf, buffers: &[gltf::buffer::Data]) -> Result<Vec<Skin>, CoreError> {

        gltf.skins().map(|skin| {

            let joints: Vec<usize> = skin.joints().map(|joint| joint.index()).collect();

            // Sans accesseur, la spec impose l'identité pour chaque joint.
            let inverse_bind_matrices: Vec<Mat4> = match skin.reader(|b| Some(&buffers[b.index()])).read_inverse_bind_matrices() {
                Some(matrices) => matrices.map(|matrix| Mat4::from_cols_array_2d(&matrix)).collect(),
                None => vec![Mat4::IDENTITY; joints.len()],
            };

            if inverse_bind_matrices.len() != joints.len() {
                return Err(CoreError::AssetServiceError);
            }

            Ok(Skin { name: skin.name().map(str::to_string), joints, inverse_bind_matrices })

        }).collect()

    }

    fn load_animations(gltf: &gltf::Gltf, buffers: &[gltf::buffer::Data]) -> Result<Vec<AnimationClip>, CoreError> {

        let mut clips = Vec::new();

        for animation in gltf.animations() {

            let animation_name = animation.name().unwrap_or("Unnamed");
            let mut channels = Vec::new();

            for channel in animation.channels() {

                let reader = channel.reader(|buffer| Some(&buffers[buffer.index()]));

                let times: Vec<f32> = reader.read_inputs()
                    .ok_or_else(|| CoreError::GenericError(format!("[Animation] '{}': temps manquants", animation_name)))?
                    .collect();

                let outputs = reader.read_outputs()
                    .ok_or_else(|| CoreError::GenericError(format!("[Animation] '{}': valeurs manquantes", animation_name)))?;

                let interpolation = match channel.sampler().interpolation() {
                    gltf::animation::Interpolation::Step => AnimationInterpolation::Step,
                    gltf::animation::Interpolation::Linear => AnimationInterpolation::Linear,
                    gltf::animation::Interpolation::CubicSpline => AnimationInterpolation::CubicSpline,
                };

                let values_per_key = if interpolation == AnimationInterpolation::CubicSpline { 3 } else { 1 };
                let expected_values = times.len() * values_per_key;

                let values = match outputs {
                    ReadOutputs::Translations(translations) => {
                        AnimationValues::Translation(translations.map(Vec3::from_array).collect())
                    }
                    ReadOutputs::Rotations(rotations) => {
                        AnimationValues::Rotation(rotations.into_f32().map(Quat::from_array).collect())
                    }
                    ReadOutputs::Scales(scales) => {
                        AnimationValues::Scale(scales.map(Vec3::from_array).collect())
                    }
                    ReadOutputs::MorphTargetWeights(weights) => {
                        let weights: Vec<f32> = weights.into_f32().collect();
                        let target_count = if expected_values == 0 { 0 } else { weights.len() / expected_values };
                        AnimationValues::Weights { target_count, values: weights }
                    }
                };

                let value_count = match &values {
                    AnimationValues::Translation(v) | AnimationValues::Scale(v) => v.len(),
                    AnimationValues::Rotation(v) => v.len(),
                    AnimationValues::Weights { target_count, values } => {
                        if *target_count == 0 || values.len() != target_count * expected_values { 0 } else { expected_values }
                    }
                };

                if value_count != expected_values {
                    return Err(CoreError::GenericError(format!(
                        "[Animation] '{}': {} clés mais {} valeurs (attendu {})",
                        animation_name, times.len(), value_count, expected_values
                    )));
                }

                channels.push(AnimationChannel {
                    target_node: channel.target().node().index(),
                    interpolation,
                    times,
                    values,
                });

            }

            clips.push(AnimationClip::new(animation.name().map(str::to_string), channels));

        }

        Ok(clips)

    }

    /// URI de l'image d'une texture glTF (les images embarquées ne sont pas supportées).
    fn texture_uri(gltf_texture: &gltf::Texture) -> Result<String, CoreError> {
        match gltf_texture.source().source() {
            gltf::image::Source::Uri { uri, .. } => Ok(uri.to_string()),
            gltf::image::Source::View { .. } => Err(CoreError::GenericError("No URI found".to_string())),
        }
    }

    /// Fusionne les cartes ao, roughness et metallic en une texture ORM au format glTF :
    /// occlusion dans le canal R, roughness dans G, metallic dans B. Chaque carte est un couple
    /// (fichier relatif à `root_path`, canal source RGBA à lire). Une carte absente vaut 1.0 pour
    /// l'ao et la roughness, 0.0 pour le metallic. Si les tailles diffèrent, les cartes sont
    /// redimensionnées sur la première carte présente (dans l'ordre ao, roughness, metallic).
    fn build_orm_texture(root_path: &Path, ao: Option<(&str, usize)>, roughness: Option<(&str, usize)>, metallic: Option<(&str, usize)>, mip_level_limit: u32) -> Result<Texture, CoreError> {

        let open_channel = |(file, channel): (&str, usize)| -> Result<image::GrayImage, CoreError> {
            let path = root_path.join(file);
            let rgba = image::open(&path)
                .map_err(|e| CoreError::GenericError(format!("[Material] impossible de lire '{}': {}", path.display(), e)))?
                .to_rgba8();
            let (width, height) = rgba.dimensions();
            let data = rgba.pixels().map(|pixel| pixel.0[channel]).collect();
            image::GrayImage::from_raw(width, height, data).ok_or(CoreError::AssetServiceError)
        };

        let images = [ao, roughness, metallic].map(|map| map.map(&open_channel).transpose());
        let [ao_image, roughness_image, metallic_image] = images;
        let mut images = [ao_image?, roughness_image?, metallic_image?];

        let (width, height) = images.iter().flatten().next()
            .map(|image| image.dimensions())
            .ok_or(CoreError::AssetServiceError)?;

        for image in images.iter_mut().flatten() {
            if image.dimensions() != (width, height) {
                *image = image::imageops::resize(image, width, height, image::imageops::FilterType::Triangle);
            }
        }

        let [ao_image, roughness_image, metallic_image] = images;

        let mut packed = image::RgbaImage::new(width, height);
        for (x, y, pixel) in packed.enumerate_pixels_mut() {
            let ao_value = ao_image.as_ref().map_or(255, |image| image.get_pixel(x, y).0[0]);
            let roughness_value = roughness_image.as_ref().map_or(255, |image| image.get_pixel(x, y).0[0]);
            let metallic_value = metallic_image.as_ref().map_or(0, |image| image.get_pixel(x, y).0[0]);
            *pixel = image::Rgba([ao_value, roughness_value, metallic_value, 255]);
        }

        let mipmaps = AssetLoader::create_mipmaps(packed, mip_level_limit.max(1));

        Ok(Texture {
            size: Dimension::new(width, height),
            mip_levels: mipmaps.len() as u32,
            format: TextureFormat::Rgba8,
            source: TextureSource::Uncompressed {
                pixels: mipmaps
            },
            filename: Some("orm".to_string()),
        })

    }

    pub fn load_texture_worker(path: &str, filename: &str, mip_level_limit: u32) -> Result<LoadedTexture, CoreError> {

        trace!("loading texture {}/{}", path, filename);
        let start = Instant::now();

        let texture_path = Path::new(path).join(filename);
        let texture = AssetLoader::load_texture(&texture_path, mip_level_limit)?;

        trace!("Texture fully loaded in {}", start.elapsed().as_millis());

        Ok(
            LoadedTexture {
                texture
            }
        )

    }

    pub fn load_binary_texture_worker(width: u32, height: u32, data: Vec<u8>) -> Result<LoadedTexture, CoreError> {

        trace!("loading binary texture");
        let start = Instant::now();

        let texture = AssetLoader::load_binary_texture(width, height, data)?;

        trace!("Texture fully loaded in {}", start.elapsed().as_millis());

        Ok(
            LoadedTexture {
                texture
            }
        )

    }

}

//Private
impl AssetLoader {

    fn compute_normals(
        positions: &[[f32; 3]],
        indices: &[u32],
        mode: gltf::mesh::Mode,
    ) -> Vec<[f32; 3]> {
        let mut normals = vec![Vec3::ZERO; positions.len()];

        match mode {
            gltf::mesh::Mode::Triangles => {
                for triangle in indices.chunks_exact(3) {
                    Self::accumulate_face_normal(
                        positions,
                        &mut normals,
                        [triangle[0], triangle[1], triangle[2]],
                    );
                }
            }
            gltf::mesh::Mode::TriangleStrip => {
                for i in 0..indices.len().saturating_sub(2) {
                    let triangle = if i % 2 == 0 {
                        [indices[i], indices[i + 1], indices[i + 2]]
                    } else {
                        [indices[i + 1], indices[i], indices[i + 2]]
                    };
                    Self::accumulate_face_normal(positions, &mut normals, triangle);
                }
            }
            gltf::mesh::Mode::TriangleFan => {
                for i in 1..indices.len().saturating_sub(1) {
                    Self::accumulate_face_normal(
                        positions,
                        &mut normals,
                        [indices[0], indices[i], indices[i + 1]],
                    );
                }
            }
            _ => {}
        }

        normals
            .into_iter()
            .map(|normal| {
                if normal.is_finite() && normal.length_squared() > 0.0 {
                    normal.normalize().to_array()
                } else {
                    Vec3::Z.to_array()
                }
            })
            .collect()
    }

    fn accumulate_face_normal(
        positions: &[[f32; 3]],
        normals: &mut [Vec3],
        triangle: [u32; 3],
    ) {
        let [i0, i1, i2] = triangle.map(|index| index as usize);
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            positions.get(i0),
            positions.get(i1),
            positions.get(i2),
        ) else {
            return;
        };

        let face_normal =
            (Vec3::from(p1) - Vec3::from(p0)).cross(Vec3::from(p2) - Vec3::from(p0));
        if face_normal.is_finite() && face_normal.length_squared() > 0.0 {
            normals[i0] += face_normal;
            normals[i1] += face_normal;
            normals[i2] += face_normal;
        }
    }

    fn compute_tangents(positions: &[[f32; 3]], uvs: &[[f32; 2]], indices: &[u32],) -> Vec<[f32; 4]> {

        let mut tangents = vec![[0.0; 3]; positions.len()];

        for triangle in indices.chunks_exact(3) {

            let i0 = triangle[0] as usize;
            let i1 = triangle[1] as usize;
            let i2 = triangle[2] as usize;

            let p0 = Vec3::from(positions[i0]);
            let p1 = Vec3::from(positions[i1]);
            let p2 = Vec3::from(positions[i2]);

            let uv0 = Vec2::from(uvs[i0]);
            let uv1 = Vec2::from(uvs[i1]);
            let uv2 = Vec2::from(uvs[i2]);

            let edge1 = p1 - p0;
            let edge2 = p2 - p0;

            let delta_uv1 = uv1 - uv0;
            let delta_uv2 = uv2 - uv0;

            let denom = delta_uv1.x * delta_uv2.y - delta_uv2.x * delta_uv1.y;

            if denom.abs() < 1e-6 {
                continue;
            }

            let r = 1.0 / denom;

            let tangent = (edge1 * delta_uv2.y - edge2 * delta_uv1.y) * r;

            for index in [i0, i1, i2] {
                tangents[index][0] += tangent.x;
                tangents[index][1] += tangent.y;
                tangents[index][2] += tangent.z;
            }

        }

        tangents
            .into_iter()
            .map(|t| {
                let t = glam::Vec3::from(t).normalize_or_zero();
                [t.x, t.y, t.z, 1.0]
            })
            .collect()

    }

    fn fallback_tangent(normal: Vec3) -> Vec4 {
        let n = normal.normalize_or_zero();
        let reference = if n.y.abs() < 0.999 { Vec3::Y } else { Vec3::X };
        n.cross(reference).normalize_or_zero().extend(1.0)
    }

}
