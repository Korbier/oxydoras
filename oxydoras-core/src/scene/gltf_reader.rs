//! Du fichier glTF vers un [`ModelFile`]. Rien ici ne touche au GPU ni à la scène.
//!
//! Le crate `gltf` lit le JSON et décode les nombres, mais fait confiance aux tailles écrites dans le fichier : des données trop courtes le font
//! paniquer. [`check_accessor`] passe donc toujours avant lui.
//!
//! Un piège de vocabulaire : un « mesh » de glTF contient plusieurs « primitives », une par matériau. C'est la primitive qui correspond à notre
//! [`Mesh`].

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use gltf::accessor::{DataType, Dimensions};
use gltf::animation::Property;
use gltf::animation::util::ReadOutputs;
use gltf::image::Source;
use gltf::json::validation::Checked;
use gltf::material::AlphaMode;
use gltf::mesh::Mode;
use gltf::texture::{MagFilter, MinFilter, WrappingMode};
use gltf::{Accessor, Gltf, Primitive, Semantic, buffer};
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};
use tracing::warn;
use crate::error::CoreError;
use crate::rendering::asset::{Material, Texture, TextureKind, Transparency};
use crate::rendering::mesh::{Mesh, Vertex, VertexJoints};
use crate::scene::animation::{Animation, Interpolation, Keys, Track, TrackValues};
use crate::scene::model::{FileMaterial, ModelFile, ModelJoint, ModelNode, ModelProblem, Part, file_name};
use crate::scene::Transform;

pub(super) fn read(path: &Path) -> Result<ModelFile, CoreError> {
    let content = fs::read(path).map_err(|cause| CoreError::ModelFileError { path: path.to_path_buf(), cause })?;
    let refuse = |cause| CoreError::ModelInvalidContent { path: path.to_path_buf(), cause };
    let invalid = |cause| CoreError::ModelInvalidGltf { path: path.to_path_buf(), cause: Box::new(cause) };

    // Vérifié ici d'abord, pour un message plus clair que celui du crate.
    let Gltf { document, blob } = Gltf::from_slice_without_validation(&content).map_err(invalid)?;
    if let Some(name) = document.extensions_required().next() {
        return Err(refuse(ModelProblem::UnsupportedExtension { name: name.to_string() }));
    }
    let mut json = document.into_json();
    // Le crate panique sur une image incomplète. Le format est deviné plus tard, d'après les données ; un nom vide donnera une image illisible.
    for image in &mut json.images {
        if image.buffer_view.is_some() {
            image.mime_type.get_or_insert_with(|| gltf::json::image::MimeType("image/png".to_string()));
        } else {
            image.uri.get_or_insert_default();
        }
    }
    // La vérification du crate panique elle-même sur ce cas précis.
    for (index, mesh) in json.meshes.iter().enumerate() {
        let mut attributes = mesh.primitives.iter().flat_map(|primitive| primitive.attributes.values());
        if attributes.any(|accessor| accessor.value() >= json.accessors.len()) {
            return Err(refuse(ModelProblem::InvalidMesh {
                mesh: label("mesh", mesh.name.as_deref(), index),
                reason: "ses données ne sont pas dans le fichier".to_string(),
            }));
        }
    }
    // Elle ne regarde pas non plus ce qu'une piste anime.
    for (index, animation) in json.animations.iter().enumerate() {
        if animation.channels.iter().any(|channel| channel.target.node.value() >= json.nodes.len() || channel.target.path == Checked::Invalid) {
            return Err(refuse(ModelProblem::InvalidAnimation {
                animation: label("animation", animation.name.as_deref(), index),
                reason: "une piste anime un nœud ou une propriété qui n'existe pas".to_string(),
            }));
        }
    }
    let document = gltf::Document::from_json(json).map_err(invalid)?;

    let folder = path.parent().unwrap_or(Path::new(""));
    let mut reader = Reader {
        path,
        folder,
        buffers: read_buffers(path, folder, &document, blob)?,
        file: ModelFile::empty(path),
        meshes: HashMap::new(),
        skins: HashMap::new(),
        materials: HashMap::new(),
        textures: HashMap::new(),
        surface_textures: HashMap::new(),
        ignored: BTreeSet::new(),
    };
    let places = reader.read_nodes(&document).map_err(refuse)?;
    reader.read_animations(&document, &places).map_err(refuse)?;
    reader.warn_about_ignored(&document);
    Ok(reader.file)
}

impl ModelFile {
    fn empty(path: &Path) -> Self {
        Self {
            name: file_name(path),
            nodes: Vec::new(),
            skins: Vec::new(),
            meshes: Vec::new(),
            textures: Vec::new(),
            materials: Vec::new(),
            animations: Vec::new(),
        }
    }
}

/// Les données des meshes : dans le `.glb`, dans des fichiers à côté, ou écrites en base64 dans le JSON.
fn read_buffers(path: &Path, folder: &Path, document: &gltf::Document, mut blob: Option<Vec<u8>>) -> Result<Vec<Vec<u8>>, CoreError> {
    document
        .buffers()
        .map(|buffer| {
            let data = buffer::Data::from_source_and_blob(buffer.source(), Some(folder), &mut blob).map_err(|cause| match (cause, buffer.source()) {
                (gltf::Error::Io(cause), buffer::Source::Uri(uri)) => CoreError::ModelFileError { path: folder.join(uri), cause },
                (cause, _) => CoreError::ModelInvalidGltf { path: path.to_path_buf(), cause: Box::new(cause) },
            })?;
            let (expected, actual) = (buffer.length(), data.len());
            if actual < expected {
                return Err(CoreError::ModelInvalidContent { path: path.to_path_buf(), cause: ModelProblem::BufferTooShort { buffer: buffer.index(), expected, actual } });
            }
            Ok(data.0)
        })
        .collect()
}

/// L'image du métal et de la rugosité, puis celle de l'occlusion avec les bits de sa force.
type SurfaceKey = (Option<usize>, Option<(usize, u32)>);

/// Ne lit que ce que les nœuds utilisent, et une seule fois : dix nœuds peuvent montrer le même mesh.
struct Reader<'a> {
    path: &'a Path,
    folder: &'a Path,
    buffers: Vec<Vec<u8>>,
    file: ModelFile,

    // Du numéro dans le fichier à la place dans `file`.
    meshes: HashMap<usize, Vec<Part>>,
    skins: HashMap<usize, usize>,
    /// `None` pour les primitives sans matériau.
    materials: HashMap<Option<usize>, usize>,
    /// Une même image peut servir de couleur et de donnée : il en faut alors deux.
    textures: HashMap<(usize, TextureKind), Option<usize>>,
    surface_textures: HashMap<SurfaceKey, usize>,

    /// Ce que le modèle contient et que le moteur ne montre pas encore.
    ignored: BTreeSet<&'static str>,
}

impl Reader<'_> {
    /// Renvoie la place de chaque nœud dans `file`, ou `None` s'il n'est pas dans la scène.
    fn read_nodes(&mut self, document: &gltf::Document) -> Result<Vec<Option<usize>>, ModelProblem> {
        let mut has_parent = vec![false; document.nodes().len()];
        document.nodes().flat_map(|node| node.children()).for_each(|child| has_parent[child.index()] = true);
        // Un fichier peut contenir plusieurs scènes, ou aucune s'il sert de bibliothèque.
        let mut stack: Vec<_> = match document.default_scene().or_else(|| document.scenes().next()) {
            Some(scene) => scene.nodes().map(|node| (node, None)).collect(),
            None => document.nodes().filter(|node| !has_parent[node.index()]).map(|node| (node, None)).collect(),
        };
        stack.reverse();

        let mut places = vec![None; has_parent.len()];
        while let Some((node, parent)) = stack.pop() {
            let label = label("nœud", node.name(), node.index());
            // Le crate ne le vérifie pas, et une boucle ne finirait jamais.
            let place = self.file.nodes.len();
            if places[node.index()].replace(place).is_some() {
                return Err(ModelProblem::NotATree { node: label });
            }
            let transform = read_transform(&node).ok_or_else(|| ModelProblem::InvalidNode { node: label, reason: "sa place n'est pas faite de vrais nombres".to_string() })?;
            let mut parts = match node.mesh() {
                Some(mesh) => self.read_mesh(&mesh)?,
                None => Vec::new(),
            };
            if let Some(skin) = node.skin() {
                self.attach_skin(&skin, &mut parts)?;
            }
            self.file.nodes.push(ModelNode { name: node.name().map(str::to_string), parent, transform, parts });
            // À l'envers : le dernier empilé est lu en premier.
            let children: Vec<_> = node.children().map(|child| (child, Some(place))).collect();
            stack.extend(children.into_iter().rev());
        }
        self.read_skins(document, &places)?;
        Ok(places)
    }

    /// Le squelette n'est lu qu'ensuite : tous ses os ne sont pas encore connus.
    fn attach_skin(&mut self, skin: &gltf::Skin, parts: &mut [Part]) -> Result<(), ModelProblem> {
        let joint_count = skin.joints().count() as u32;
        for part in parts {
            let needed = self.file.meshes[part.mesh].joint_count();
            if needed > joint_count {
                let reason = format!("un sommet suit l'os n° {}, mais il n'y en a que {joint_count}", needed - 1);
                return Err(ModelProblem::InvalidSkeleton { skeleton: label("squelette", skin.name(), skin.index()), reason });
            }
            if needed > 0 {
                let next = self.skins.len();
                part.skin = Some(*self.skins.entry(skin.index()).or_insert(next));
            }
        }
        Ok(())
    }

    /// Ceux qu'un mesh utilise.
    fn read_skins(&mut self, document: &gltf::Document, places: &[Option<usize>]) -> Result<(), ModelProblem> {
        self.file.skins = vec![Vec::new(); self.skins.len()];
        for skin in document.skins() {
            let Some(&place) = self.skins.get(&skin.index()) else { continue };
            self.file.skins[place] = self.read_skin(&skin, places).map_err(|reason| ModelProblem::InvalidSkeleton { skeleton: label("squelette", skin.name(), skin.index()), reason })?;
        }
        Ok(())
    }

    fn read_skin(&self, skin: &gltf::Skin, places: &[Option<usize>]) -> Result<Vec<ModelJoint>, String> {
        let nodes = skin.joints().map(|joint| places[joint.index()].ok_or_else(|| format!("{} n'est pas dans la scène", label("nœud", joint.name(), joint.index())))).collect::<Result<Vec<_>, _>>()?;
        // Sans matrices, la peau a été dessinée dans le repère de chaque os.
        let mut matrices = vec![Mat4::IDENTITY; nodes.len()];
        if let Some(accessor) = skin.inverse_bind_matrices() {
            check_accessor(&accessor, Dimensions::Mat4, &[DataType::F32], &self.buffers).map_err(|reason| format!("matrices des os, {reason}"))?;
            let reader = skin.reader(|buffer| self.buffers.get(buffer.index()).map(Vec::as_slice));
            let read: Vec<_> = reader.read_inverse_bind_matrices().ok_or("aucune matrice")?.map(|matrix| Mat4::from_cols_array_2d(&matrix)).collect();
            if read.len() < nodes.len() {
                return Err(format!("il manque des matrices : {} pour {} os", read.len(), nodes.len()));
            }
            matrices = read;
        }
        if matrices.iter().any(|matrix| !matrix.is_finite()) {
            return Err("une matrice n'est pas faite de vrais nombres".to_string());
        }
        Ok(nodes.into_iter().zip(matrices).map(|(node, joint_from_mesh)| ModelJoint { node, joint_from_mesh }).collect())
    }

    fn read_animations(&mut self, document: &gltf::Document, places: &[Option<usize>]) -> Result<(), ModelProblem> {
        for animation in document.animations() {
            let invalid = |reason| ModelProblem::InvalidAnimation { animation: label("animation", animation.name(), animation.index()), reason };
            let mut tracks = Vec::new();
            for channel in animation.channels() {
                if channel.target().property() == Property::MorphTargetWeights {
                    self.ignored.insert("déformations (morph targets)");
                    continue;
                }
                // Une autre scène du fichier peut avoir ses propres nœuds.
                let Some(node) = places[channel.target().node().index()] else { continue };
                tracks.push(Track { node, values: self.read_track(&channel).map_err(invalid)? });
            }
            let name = animation.name().map_or_else(|| format!("animation {}", animation.index()), str::to_string);
            self.file.animations.push(Animation::new(name, tracks));
        }
        Ok(())
    }

    fn read_track(&self, channel: &gltf::animation::Channel) -> Result<TrackValues, String> {
        let (sampler, property) = (channel.sampler(), channel.target().property());
        let (dimensions, types): (_, &[DataType]) = match property {
            Property::Rotation => (Dimensions::Vec4, &[DataType::F32, DataType::I8, DataType::U8, DataType::I16, DataType::U16]),
            _ => (Dimensions::Vec3, &[DataType::F32]),
        };
        check_accessor(&sampler.input(), Dimensions::Scalar, &[DataType::F32], &self.buffers).map_err(|reason| format!("instants des clés, {reason}"))?;
        check_accessor(&sampler.output(), dimensions, types, &self.buffers).map_err(|reason| format!("{property:?}, {reason}"))?;

        let reader = channel.reader(|buffer| self.buffers.get(buffer.index()).map(Vec::as_slice));
        let times: Vec<f32> = reader.read_inputs().ok_or("aucun instant")?.collect();
        if times.iter().any(|time| !time.is_finite()) || !times.is_sorted() {
            return Err("les instants de ses clés ne sont pas dans l'ordre".to_string());
        }
        let interpolation = match sampler.interpolation() {
            gltf::animation::Interpolation::Step => Interpolation::Step,
            gltf::animation::Interpolation::Linear => Interpolation::Linear,
            gltf::animation::Interpolation::CubicSpline => Interpolation::CubicSpline,
        };
        Ok(match reader.read_outputs().ok_or("aucune valeur")? {
            ReadOutputs::Translations(values) => TrackValues::Translation(read_keys(times, values.map(Vec3::from), interpolation, Vec3::is_finite)?),
            ReadOutputs::Scales(values) => TrackValues::Scale(read_keys(times, values.map(Vec3::from), interpolation, Vec3::is_finite)?),
            ReadOutputs::Rotations(values) => TrackValues::Rotation(read_keys(times, values.into_f32().map(Quat::from_array), interpolation, Quat::is_finite)?),
            ReadOutputs::MorphTargetWeights(_) => return Err("propriété inattendue".to_string()),
        })
    }

    fn read_mesh(&mut self, mesh: &gltf::Mesh) -> Result<Vec<Part>, ModelProblem> {
        if let Some(parts) = self.meshes.get(&mesh.index()) {
            return Ok(parts.clone());
        }
        let mut parts = Vec::new();
        for primitive in mesh.primitives() {
            let read = self.read_primitive(&primitive).map_err(|reason| ModelProblem::InvalidMesh { mesh: label("mesh", mesh.name(), mesh.index()), reason })?;
            self.file.meshes.push(read);
            parts.push(Part { mesh: self.file.meshes.len() - 1, material: self.read_material(&primitive.material()), skin: None });
        }
        self.meshes.insert(mesh.index(), parts.clone());
        Ok(parts)
    }

    fn read_primitive(&mut self, primitive: &Primitive) -> Result<Mesh, String> {
        if primitive.mode() != Mode::Triangles {
            return Err(format!("dessiné en {:?}, alors que le moteur ne lit que des triangles séparés", primitive.mode()));
        }
        for (semantic, accessor) in primitive.attributes() {
            let (dimensions, types): (_, &[DataType]) = match semantic {
                Semantic::Positions | Semantic::Normals => (Dimensions::Vec3, &[DataType::F32]),
                Semantic::Tangents => (Dimensions::Vec4, &[DataType::F32]),
                Semantic::TexCoords(0) => (Dimensions::Vec2, &[DataType::F32, DataType::U8, DataType::U16]),
                Semantic::Joints(0) => (Dimensions::Vec4, &[DataType::U8, DataType::U16]),
                Semantic::Weights(0) => (Dimensions::Vec4, &[DataType::F32, DataType::U8, DataType::U16]),
                Semantic::Joints(_) | Semantic::Weights(_) => {
                    self.ignored.insert("plus de quatre os par sommet");
                    continue;
                }
                Semantic::Colors(_) => {
                    self.ignored.insert("couleurs des sommets");
                    continue;
                }
                _ => continue,
            };
            check_accessor(&accessor, dimensions, types, &self.buffers).map_err(|reason| format!("{semantic:?}, {reason}"))?;
        }
        if let Some(indices) = primitive.indices() {
            check_accessor(&indices, Dimensions::Scalar, &[DataType::U8, DataType::U16, DataType::U32], &self.buffers).map_err(|reason| format!("indices, {reason}"))?;
        }
        if primitive.morph_targets().len() > 0 {
            self.ignored.insert("déformations (morph targets)");
        }

        let reader = primitive.reader(|buffer| self.buffers.get(buffer.index()).map(Vec::as_slice));
        let positions: Vec<_> = reader.read_positions().ok_or("aucune position")?.map(Vec3::from).collect();
        let normals: Option<Vec<_>> = reader.read_normals().map(|normals| normals.map(Vec3::from).collect());
        let uvs: Option<Vec<_>> = reader.read_tex_coords(0).map(|uvs| uvs.into_f32().map(Vec2::from).collect());
        let tangents: Option<Vec<_>> = reader.read_tangents().map(|tangents| tangents.map(Vec4::from).collect());
        let joints = match (reader.read_joints(0), reader.read_weights(0)) {
            (Some(joints), Some(weights)) => {
                let (joints, weights): (Vec<_>, Vec<_>) = (joints.into_u16().collect(), weights.into_f32().collect());
                if joints.len() != weights.len() {
                    return Err(format!("{} sommets avec des os, mais {} avec des poids", joints.len(), weights.len()));
                }
                joints.into_iter().zip(weights).map(|(joints, weights)| VertexJoints::new(joints, weights)).collect()
            }
            (None, None) => Vec::new(),
            _ => return Err("des os sans poids, ou des poids sans os".to_string()),
        };
        // Sans indices, les sommets se suivent.
        let indices = reader.read_indices().map_or_else(|| (0..positions.len() as u32).collect(), |indices| indices.into_u32().collect());

        let counts = [normals.as_ref().map(Vec::len), uvs.as_ref().map(Vec::len), tangents.as_ref().map(Vec::len)];
        if counts.into_iter().flatten().any(|count| count != positions.len()) {
            return Err(format!("tous ses sommets n'ont pas les mêmes données : {} positions", positions.len()));
        }
        let vertices = positions
            .iter()
            .enumerate()
            .map(|(index, &position)| Vertex {
                position,
                normal: normals.as_ref().map_or(Vec3::ZERO, |normals| normals[index].normalize_or_zero()),
                uv: uvs.as_ref().map_or(Vec2::ZERO, |uvs| uvs[index]),
                tangent: tangents.as_ref().map_or(Vec4::ZERO, |tangents| read_tangent(tangents[index])),
            })
            .collect();
        let mesh = Mesh { vertices, indices, joints };
        if mesh.vertices.iter().any(|vertex| !vertex.position.is_finite() || !vertex.uv.is_finite()) {
            return Err("un sommet n'est pas fait de vrais nombres".to_string());
        }
        mesh.validate().map_err(|error| match error {
            CoreError::MeshInvalid { reason } => reason,
            other => other.to_string(),
        })?;
        Ok(if normals.is_some() { mesh } else { with_flat_normals(&mesh) })
    }

    fn read_material(&mut self, material: &gltf::Material) -> usize {
        if let Some(place) = self.materials.get(&material.index()) {
            return *place;
        }
        let surface = material.pbr_metallic_roughness();
        let [red, green, blue, opacity] = surface.base_color_factor();
        let read = Material {
            base_color: Vec3::new(red, green, blue),
            metallic: surface.metallic_factor(),
            roughness: surface.roughness_factor(),
            emissive: material.emissive_factor().into(),
            transparency: match (material.alpha_mode(), material.alpha_cutoff().unwrap_or(0.5)) {
                // glTF multiplie l'opacité de la texture avant de la comparer : diviser le seuil revient au même. Un seuil nul garde tout.
                (AlphaMode::Mask, cutoff) if cutoff > 0.0 => Transparency::Cutout { threshold: cutoff / opacity },
                (AlphaMode::Opaque | AlphaMode::Mask, _) => Transparency::Opaque,
                (AlphaMode::Blend, _) => Transparency::Blended { opacity },
            },
            double_sided: material.double_sided(),
            ..Default::default()
        };

        let base_color_texture = surface.base_color_texture().and_then(|info| self.read_texture(&info.texture(), info.tex_coord(), TextureKind::Color));
        let normal_map = material.normal_texture().and_then(|info| {
            if info.scale() != 1.0 {
                self.ignored.insert("force des normal maps");
            }
            self.read_texture(&info.texture(), info.tex_coord(), TextureKind::Data)
        });
        let surface_texture = self.read_surface_texture(material);
        // Multipliée par du noir, elle ne se verrait pas.
        let emissive_texture = material.emissive_texture().filter(|_| read.emissive != Vec3::ZERO).and_then(|info| self.read_texture(&info.texture(), info.tex_coord(), TextureKind::Color));
        self.file.materials.push(FileMaterial { material: read, base_color_texture, normal_map, surface_texture, emissive_texture });
        let place = self.file.materials.len() - 1;
        self.materials.insert(material.index(), place);
        place
    }

    /// `None` pour une normal map illisible : du magenta y donnerait un faux relief, et une surface plate vaut mieux.
    fn read_texture(&mut self, texture: &gltf::Texture, uv_set: u32, kind: TextureKind) -> Option<usize> {
        self.check_settings(texture, uv_set);
        let image = texture.source();
        if let Some(place) = self.textures.get(&(image.index(), kind)) {
            return *place;
        }
        let read = match self.read_image(&image) {
            Some(texture) => Some(Texture { kind, ..texture }),
            None => (kind == TextureKind::Color).then(|| Texture::from_fn(1, 1, |_, _| [255, 0, 255, 255])),
        };
        let place = read.map(|texture| self.push_texture(texture));
        self.textures.insert((image.index(), kind), place);
        place
    }

    /// Le fichier a deux images : l'une pour le métal, dans le bleu, et la rugosité, dans le vert ; l'autre pour l'occlusion, dans le rouge. Souvent, c'est
    /// la même. Sinon, elles sont réunies ici, et le shader n'en lit qu'une par pixel.
    fn read_surface_texture(&mut self, material: &gltf::Material) -> Option<usize> {
        let metal = material.pbr_metallic_roughness().metallic_roughness_texture().map(|info| {
            self.check_settings(&info.texture(), info.tex_coord());
            info.texture().source()
        });
        let occlusion = material.occlusion_texture().and_then(|info| {
            self.check_settings(&info.texture(), info.tex_coord());
            // Avec d'autres coordonnées, les ombres tomberaient au mauvais endroit : mieux vaut aucune.
            (info.tex_coord() == 0).then(|| (info.texture().source(), info.strength().clamp(0.0, 1.0)))
        });
        if metal.is_none() && occlusion.is_none() {
            return None;
        }
        let key = (metal.as_ref().map(gltf::Image::index), occlusion.as_ref().map(|(image, strength)| (image.index(), strength.to_bits())));
        if let Some(place) = self.surface_textures.get(&key) {
            return Some(*place);
        }

        let one_pixel = |color| Texture::from_fn(1, 1, |_, _| color);
        let mut surface = match &metal {
            // Une image illisible ne dit pas où est le métal : nulle part, plutôt que partout.
            Some(image) => self.read_image(image).unwrap_or_else(|| one_pixel([255, 255, 0, 255])),
            None => one_pixel([255; 4]),
        };
        match &occlusion {
            Some((image, strength)) if metal.as_ref().is_some_and(|metal| metal.index() == image.index()) => surface.pixels.iter_mut().for_each(|pixel| pixel[0] = weaken(pixel[0], *strength)),
            // Le rouge de l'image du métal n'a pas de sens pour glTF : il ne faut pas le lire comme une occlusion.
            _ => surface.pixels.iter_mut().for_each(|pixel| pixel[0] = 255),
        }
        if let Some((image, strength)) = &occlusion
            && metal.as_ref().is_none_or(|metal| metal.index() != image.index())
            && let Some(occlusion) = self.read_image(image)
        {
            // À la taille de la plus grande, pour ne perdre aucun détail.
            let size = (surface.width.max(occlusion.width), surface.height.max(occlusion.height));
            let occlusion = resized(occlusion, size);
            surface = resized(surface, size);
            surface.pixels.iter_mut().zip(&occlusion.pixels).for_each(|(pixel, occlusion)| pixel[0] = weaken(occlusion[0], *strength));
        }
        let place = self.push_texture(Texture { kind: TextureKind::Data, ..surface });
        self.surface_textures.insert(key, place);
        Some(place)
    }

    fn push_texture(&mut self, texture: Texture) -> usize {
        self.file.textures.push(texture);
        self.file.textures.len() - 1
    }

    /// Note ce que le fichier demande et que le moteur ne sait pas faire.
    fn check_settings(&mut self, texture: &gltf::Texture, uv_set: u32) {
        if uv_set != 0 {
            self.ignored.insert("secondes coordonnées de texture");
        }
        let sampler = texture.sampler();
        let repeats = [sampler.wrap_s(), sampler.wrap_t()] == [WrappingMode::Repeat; 2];
        let is_smooth = sampler.mag_filter() != Some(MagFilter::Nearest) && !matches!(sampler.min_filter(), Some(MinFilter::Nearest | MinFilter::NearestMipmapNearest | MinFilter::NearestMipmapLinear));
        if !repeats || !is_smooth {
            self.ignored.insert("réglages de lecture des textures");
        }
    }

    /// `None`, avec un avertissement, si elle est illisible.
    fn read_image(&self, image: &gltf::Image) -> Option<Texture> {
        self.decode_image(image).inspect_err(|reason| warn!("[Model] {}, {} illisible : {reason}", self.path.display(), label("image", image.name(), image.index()))).ok()
    }

    fn decode_image(&self, image: &gltf::Image) -> Result<Texture, String> {
        let outside_file;
        let encoded = match image.source() {
            Source::View { view, .. } => view_bytes(&view, &self.buffers).ok_or("ses données dépassent la fin du fichier")?,
            // La même fonction que pour les données des meshes : elle connaît les fichiers voisins et le base64.
            Source::Uri { uri, .. } => {
                outside_file = buffer::Data::from_source(buffer::Source::Uri(uri), Some(self.folder)).map_err(|error| {
                    let place = if uri.starts_with("data:") { PathBuf::from("base64") } else { self.folder.join(uri) };
                    format!("{} : {error}", place.display())
                })?;
                &outside_file.0
            }
        };
        let texture = Texture::decode(encoded, TextureKind::Color, &self.path.display().to_string()).map_err(|error| error.to_string())?;
        texture.validate().map_err(|error| error.to_string())?;
        Ok(texture)
    }

    /// Un seul message, pour ne pas noyer les autres.
    fn warn_about_ignored(&mut self, document: &gltf::Document) {
        let ignored: Vec<_> = self.ignored.iter().copied().chain(document.extensions_used()).collect();
        if !ignored.is_empty() {
            warn!("[Model] {} : pas encore géré, donc ignoré : {}", self.path.display(), ignored.join(", "));
        }
    }
}

/// De quoi retrouver l'élément dans le fichier, même sans nom. Les numéros partent de 0, comme dans le JSON.
fn label(kind: &str, name: Option<&str>, index: usize) -> String {
    match name {
        Some(name) => format!("{kind} n° {index} « {name} »"),
        None => format!("{kind} n° {index}"),
    }
}

fn read_keys<T: Copy>(times: Vec<f32>, values: impl Iterator<Item = T>, interpolation: Interpolation, is_finite: impl Fn(T) -> bool) -> Result<Keys<T>, String> {
    let values: Vec<_> = values.collect();
    if values.len() != times.len() * interpolation.values_per_key() {
        return Err(format!("{} valeurs pour {} clés", values.len(), times.len()));
    }
    if !values.iter().all(|value| is_finite(*value)) {
        return Err("une clé n'est pas faite de vrais nombres".to_string());
    }
    Ok(Keys { times, values, interpolation })
}

/// `None` si un nombre est infini. Le repère du moteur est celui de glTF : il n'y a rien à convertir.
fn read_transform(node: &gltf::Node) -> Option<Transform> {
    let (translation, rotation, scale) = node.transform().decomposed();
    // Une matrice d'échelle nulle n'a pas de rotation : le calcul donne alors autre chose qu'un nombre.
    let rotation = Quat::from_array(rotation);
    let rotation = if rotation.is_finite() && rotation.length_squared() > 0.0 { rotation.normalize() } else { Quat::IDENTITY };
    let transform = Transform { translation: translation.into(), rotation, scale: scale.into() };
    (transform.translation.is_finite() && transform.scale.is_finite()).then_some(transform)
}

/// Zéro si elle est inutilisable : `Meshes::add` les recalculera.
fn read_tangent(tangent: Vec4) -> Vec4 {
    match tangent.truncate().try_normalize() {
        Some(direction) => direction.extend(if tangent.w < 0.0 { -1.0 } else { 1.0 }),
        None => Vec4::ZERO,
    }
}

/// L'occlusion d'un pixel, quand le fichier n'en veut qu'une partie. À une force de 0, tout est à découvert.
fn weaken(occlusion: u8, strength: f32) -> u8 {
    (255.0 - strength * (255.0 - f32::from(occlusion))).round() as u8
}

/// Les nouveaux pixels sont des mélanges de leurs voisins.
fn resized(texture: Texture, (width, height): (u32, u32)) -> Texture {
    if (texture.width, texture.height) == (width, height) {
        return texture;
    }
    let pixel = |x, y| texture.pixels[(y * texture.width + x) as usize];
    let source = RgbaImage::from_fn(texture.width, texture.height, |x, y| Rgba(pixel(x, y)));
    let image = imageops::resize(&source, width, height, FilterType::Triangle);
    Texture { width, height, pixels: image.into_raw().as_chunks::<4>().0.to_vec(), kind: texture.kind }
}

/// Le mesh a des facettes, comme le demande glTF quand le fichier ne donne pas de normales. Chaque triangle a alors ses propres sommets. Le mesh doit
/// être valide.
fn with_flat_normals(mesh: &Mesh) -> Mesh {
    let vertices: Vec<_> = mesh
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|triangle| {
            let corners = triangle.map(|index| mesh.vertices[index as usize]);
            let [a, b, c] = corners.map(|corner| corner.position);
            let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
            // Les tangentes du fichier dépendaient de normales qu'il ne donne pas.
            corners.map(|corner| Vertex { normal, tangent: Vec4::ZERO, ..corner })
        })
        .collect();
    let joints = if mesh.joints.is_empty() {
        Vec::new()
    } else {
        mesh.indices.iter().map(|index| mesh.joints[*index as usize]).collect()
    };
    Mesh { indices: (0..vertices.len() as u32).collect(), vertices, joints }
}

/// Un « accessor » décrit une liste de nombres : leur type, leur place et leur quantité. Refuse ceux que le crate ne pourrait pas lire sans paniquer.
fn check_accessor(accessor: &Accessor, dimensions: Dimensions, types: &[DataType], buffers: &[Vec<u8>]) -> Result<(), String> {
    if accessor.dimensions() != dimensions || !types.contains(&accessor.data_type()) {
        return Err(format!("type inattendu : {:?} de {:?}", accessor.dimensions(), accessor.data_type()));
    }
    let fits = |view: &buffer::View, offset: usize, count: usize, size: usize| {
        let stride = view.stride().unwrap_or(size);
        let end = count.checked_sub(1).and_then(|last| last.checked_mul(stride)).and_then(|start| start.checked_add(offset)?.checked_add(size));
        stride >= size && matches!((end, view_bytes(view, buffers)), (Some(end), Some(bytes)) if end <= bytes.len())
    };
    let is_readable = match (accessor.view(), accessor.sparse()) {
        (None, None) => false,
        (view, sparse) => {
            view.is_none_or(|view| fits(&view, accessor.offset(), accessor.count(), accessor.size()))
                // « Sparse » : une liste de changements, appliqués aux nombres d'une autre ou à des zéros.
                && sparse.is_none_or(|sparse| {
                    let (indices, values) = (sparse.indices(), sparse.values());
                    fits(&indices.view(), indices.offset(), sparse.count(), indices.index_type().size()) && fits(&values.view(), values.offset(), sparse.count(), accessor.size())
                })
        }
    };
    if is_readable { Ok(()) } else { Err("ses données sont vides, ou dépassent la fin du fichier".to_string()) }
}

/// `None` si elle dépasse.
fn view_bytes<'a>(view: &buffer::View, buffers: &'a [Vec<u8>]) -> Option<&'a [u8]> {
    let end = view.offset().checked_add(view.length())?;
    buffers.get(view.buffer().index())?.get(view.offset()..end)
}
