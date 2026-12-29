use std::collections::VecDeque;
use std::ops::Range;
use bytemuck::{NoUninit, Pod, Zeroable};
use glam::Vec3;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::vk::{VkAccessFlags, VkBufferUsageFlags, VkIndexType, VkPipelineStageFlags};
use crate::rendering::asset::{Handle, MeshUpdate, MeshUpdates};
use crate::rendering::mesh::{Mesh, Vertex, VertexJoints};
use crate::rendering::gpu::draw_list::DrawList;
use crate::rendering::gpu::shared_buffer::{Access, SharedBuffer};
use crate::rendering::{GpuMaterials, RenderContext, RenderFrame};
use crate::scene::{ObjectView, SceneView};

/// Tous les meshes, dans deux grands buffers sur le GPU : un pour les sommets, un pour les indices. Un troisième contient les os que suivent les sommets
/// des personnages : voir [`skin`](Self::skin).
///
/// Lier les deux premiers une fois suffit pour dessiner n'importe quel mesh. C'est aussi la condition du dessin indirect, où une seule commande dessine des
/// objets différents : elle ne peut pas changer de buffer en route.
///
/// ```no_run
/// use oxydoras_core::rendering::asset::MeshUpdates;
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::{GpuMeshes, RenderContext, RenderFrame, Renderer};
///
/// struct MyRenderer {
///     meshes: GpuMeshes,
/// }
///
/// impl MyRenderer {
///     fn new(context: &RenderContext, updates: MeshUpdates) -> Result<Self, GameError> {
///         Ok(Self { meshes: GpuMeshes::new(context, updates)? })
///     }
/// }
///
/// impl Renderer for MyRenderer {
///     fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
///         self.meshes.update(frame)?; // avant `begin_rendering`
///         // ... begin_rendering, pipeline, descriptor sets
///         self.meshes.draw(frame, 0, frame.view.objects.iter().map(|object| object.mesh))?; // ou `draw_objects`, avec des matériaux
///         Ok(())
///     }
/// }
/// ```
#[derive(Debug)]
pub struct GpuMeshes {
    updates: MeshUpdates,
    /// À la place donnée par le handle. `None` pour un mesh enlevé.
    placed: Vec<Option<PlacedMesh>>,
    /// Ceux qui ne sont pas encore copiés en entier, dans l'ordre d'arrivée.
    uploads: VecDeque<MeshUpload>,
    vertices: SharedBuffer,
    indices: SharedBuffer,
    /// Réservé aux meshes qui ont un squelette.
    joints: SharedBuffer,

    /// Les buffers remplacés par de plus grands. Chacun attend que la frame qui l'a remplacé soit finie, donc le retour du même
    /// `RenderFrame::index`.
    retired: Vec<Vec<Buffer>>,
}

/// Où se trouve un mesh dans les buffers partagés : de quoi remplir `draw_indexed` ou une commande indirecte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshRange {
    pub first_index: u32,
    pub index_count: u32,

    /// Ajouté par le GPU à chaque indice : ceux d'un mesh partent toujours de 0.
    pub vertex_offset: i32,
}

#[derive(Debug)]
struct PlacedMesh {
    vertices: Range<u32>,
    indices: Range<u32>,
    /// `None` pour un mesh rigide.
    joints: Option<PlacedJoints>,
    middle: Vec3,
    /// Entièrement copié : il peut être dessiné.
    is_ready: bool,
}

#[derive(Debug)]
struct PlacedJoints {
    range: Range<u32>,
    /// Le nombre d'os que le squelette doit avoir, au moins.
    count: u32,
}

/// Comment le vertex shader déforme un objet. À mettre dans ce que le jeu lui envoie pour chaque objet, puis à donner à `world_from_vertex`, de
/// `skinning.glsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
pub struct Skin {
    /// Son premier os dans `SceneView::joint_matrices`, ou `u32::MAX` pour un objet rigide.
    first_joint: u32,
    /// À ajouter au numéro d'un sommet pour trouver ses os.
    vertex_to_joints: u32,
}

impl Skin {
    pub const RIGID: Self = Self { first_joint: u32::MAX, vertex_to_joints: 0 };
}

/// Un mesh en cours de copie, repris à chaque frame là où il s'était arrêté.
#[derive(Debug)]
struct MeshUpload {
    handle: Handle<Mesh>,
    mesh: Mesh,
    /// Le nombre de sommets, d'indices et de sommets avec leurs os déjà partis.
    sent_vertices: usize,
    sent_indices: usize,
    sent_joints: usize,
}

/// Le dessin lit les sommets et les indices à la même étape.
const DRAW_READ: Access = (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::from_bits_retain(VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT.bits() | VkAccessFlags::VK_ACCESS_INDEX_READ_BIT.bits()));

/// Les os, c'est le vertex shader lui-même qui va les chercher.
const SHADER_READ: Access = (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_SHADER_BIT, VkAccessFlags::VK_ACCESS_SHADER_READ_BIT);

impl GpuMeshes {
    /// Les buffers grandissent seuls. Au départ, de quoi ranger une centaine de formes simples.
    const INITIAL_VERTICES: u32 = 32 * 1024;
    const INITIAL_INDICES: u32 = 128 * 1024;
    /// Peu : beaucoup de jeux n'ont aucun personnage.
    const INITIAL_JOINTS: u32 = 4 * 1024;

    pub fn new(context: &RenderContext, updates: MeshUpdates) -> Result<Self, VkError> {
        Ok(Self {
            updates,
            placed: Vec::new(),
            uploads: VecDeque::new(),
            vertices: SharedBuffer::new(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, DRAW_READ, size_of::<Vertex>(), Self::INITIAL_VERTICES)?,
            indices: SharedBuffer::new(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, DRAW_READ, size_of::<u32>(), Self::INITIAL_INDICES)?,
            joints: SharedBuffer::new(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_STORAGE_BUFFER_BIT, SHADER_READ, size_of::<VertexJoints>(), Self::INITIAL_JOINTS)?,
            retired: (0..context.frames_in_flight).map(|_| Vec::new()).collect(),
        })
    }

    /// Demande les meshes que les objets de la vue attendent, s'ils sont seulement déclarés. Copie sur le GPU ceux qui sont arrivés, le plus pressé d'abord, autant que le budget de la frame le permet, et rend la place de ceux qui sont partis.
    ///
    /// À appeler une fois par frame, avant `begin_rendering` : Vulkan interdit les copies pendant le dessin. Ne coûte rien quand rien ne change.
    pub fn update(&mut self, frame: &RenderFrame) -> Result<(), VkError> {
        self.retired[frame.index].clear();
        self.request_missing(frame.view);

        while let Some(update) = self.updates.next() {
            match update {
                MeshUpdate::Add(handle, mesh) => {
                    self.place(handle, &mesh);
                    self.uploads.push_back(MeshUpload { handle, mesh, sent_vertices: 0, sent_indices: 0, sent_joints: 0 });
                }
                MeshUpdate::Remove(handle) => {
                    self.uploads.retain(|upload| upload.handle != handle);
                    // La place peut resservir tout de suite, même si une frame précédente la lit encore : les copies attendent sa fin, grâce à
                    // la barrière de `SharedBuffer::begin_copies`.
                    if let Some(mesh) = self.placed.get_mut(handle.index()).and_then(Option::take) {
                        self.vertices.allocator.free(mesh.vertices);
                        self.indices.allocator.free(mesh.indices);
                        if let Some(joints) = mesh.joints {
                            self.joints.allocator.free(joints.range);
                        }
                    }
                }
            }
        }
        if self.uploads.is_empty() {
            return Ok(());
        }

        // La caméra a pu bouger depuis la dernière frame. Un mesh à moitié copié reprendra plus tard là où il en était.
        self.uploads.make_contiguous().sort_by_cached_key(|upload| self.updates.tracker.rank(upload.handle.index()));

        // Toutes les places sont connues : chaque buffer grandit une fois au plus.
        let retired = &mut self.retired[frame.index];
        self.vertices.begin_copies(frame, retired)?;
        self.indices.begin_copies(frame, retired)?;
        self.joints.begin_copies(frame, retired)?;
        while let Some(MeshUpload { handle, mesh, sent_vertices, sent_indices, sent_joints }) = self.uploads.front_mut() {
            let placed = self.placed[handle.index()].as_mut().expect("un mesh enlevé n'est plus dans la file");
            let mut bytes = copy_part(&self.vertices, frame, &mesh.vertices, sent_vertices, placed.vertices.start)? + copy_part(&self.indices, frame, &mesh.indices, sent_indices, placed.indices.start)?;
            if let Some(joints) = &placed.joints {
                bytes += copy_part(&self.joints, frame, &mesh.joints, sent_joints, joints.range.start)?;
            }
            if bytes > 0 {
                self.updates.tracker.advance(handle.index(), bytes);
            }
            if *sent_vertices < mesh.vertices.len() || *sent_indices < mesh.indices.len() || *sent_joints < mesh.joints.len() {
                break; // le budget est épuisé
            }
            placed.is_ready = true;
            self.updates.tracker.finish(handle.index());
            self.uploads.pop_front();
        }
        self.vertices.end_copies(frame.commands);
        self.indices.end_copies(frame.commands);
        self.joints.end_copies(frame.commands);
        Ok(())
    }

    /// Demande les meshes qui manquent aux objets de la vue, et mesure leur distance pour la priorité. Aussi les modèles pas encore lus, car leurs meshes
    /// ne sont pas connus.
    fn request_missing(&self, view: &SceneView) {
        self.updates.tracker.begin_frame();
        for object in view.objects.iter().filter(|object| self.range(object.mesh).is_none()) {
            self.updates.meshes.request_seen(object.mesh, view.camera_distance(object.position()));
        }
        for awaited in &view.awaited_models {
            awaited.model.request_seen(view.camera_distance(awaited.position));
        }
    }

    /// Dessine un objet par mesh de la liste, dans cet ordre, avec le pipeline et les descriptor sets déjà liés.
    ///
    /// Le shader trouve le numéro de l'objet dans `gl_InstanceIndex` : `first_object` pour le premier, puis un de plus à chaque fois. Avec
    /// plusieurs pipelines, un appel pour chacun, où `first_object` est le nombre d'objets déjà dessinés : [`SortedObjects`](crate::rendering::SortedObjects) le fait. Un objet dont le mesh a été enlevé,
    /// ou n'est pas encore arrivé en entier, n'est pas dessiné, mais il garde son numéro.
    ///
    /// Une seule commande indirecte dessine le tout, si le GPU sait le faire. Sinon, il en faut une par mesh. Dans les deux cas, les objets
    /// qui ont le même mesh coûtent moins cher quand ils se suivent : trier la liste par mesh, sauf si l'ordre compte.
    pub fn draw(&self, frame: &RenderFrame, first_object: u32, meshes: impl IntoIterator<Item = Handle<Mesh>>) -> Result<(), VkError> {
        self.draw_ranges(frame, first_object, meshes.into_iter().map(|mesh| self.range(mesh)))
    }

    /// Comme [`draw`](Self::draw), pour des objets qui ont aussi un matériau : ceux dont le matériau attend encore une texture ne sont pas dessinés
    /// non plus. Chaque objet apparaît ainsi d'un coup, complet.
    pub fn draw_objects<'a>(&self, frame: &RenderFrame, first_object: u32, objects: impl IntoIterator<Item = &'a ObjectView>, materials: &GpuMaterials) -> Result<(), VkError> {
        self.draw_ranges(frame, first_object, objects.into_iter().map(|object| self.range(object.mesh).filter(|_| materials.is_ready(object.material))))
    }

    /// Un `None` n'est pas dessiné.
    fn draw_ranges(&self, frame: &RenderFrame, first_object: u32, ranges: impl Iterator<Item = Option<MeshRange>>) -> Result<(), VkError> {
        let mut draws = DrawList::default();
        for (object, range) in (first_object..).zip(ranges) {
            if let Some(range) = range {
                draws.push(object, range);
            }
        }
        self.bind(frame.commands);
        draws.record(frame)
    }

    /// Lie les deux buffers : les sommets au binding 0, les indices en `u32`. [`draw`](Self::draw) le fait déjà.
    pub fn bind(&self, commands: &CommandBuffer) {
        commands.bind_vertex_buffers(0, &[(&self.vertices.buffer, 0)]);
        commands.bind_index_buffer(&self.indices.buffer, 0, VkIndexType::VK_INDEX_TYPE_UINT32);
    }

    /// `None` si le mesh a été enlevé, ou n'est pas encore prêt : ne pas dessiner l'objet.
    pub fn range(&self, mesh: Handle<Mesh>) -> Option<MeshRange> {
        let placed = self.placed.get(mesh.index())?.as_ref().filter(|placed| placed.is_ready)?;
        Some(MeshRange {
            first_index: placed.indices.start,
            index_count: placed.indices.end - placed.indices.start,
            vertex_offset: placed.vertices.start as i32,
        })
    }

    /// Les os que suivent les sommets, à donner à `skinning.glsl`. À lier à chaque frame, après [`update`](Self::update) : le buffer est remplacé quand il
    /// devient trop petit.
    pub fn vertex_joints(&self) -> &Buffer {
        &self.joints.buffer
    }

    /// Comment déformer cet objet. [`Skin::RIGID`] s'il n'a pas de squelette, ou si son mesh cite un os que ce squelette n'a pas : le shader lirait
    /// ceux d'un autre personnage.
    ///
    /// ```no_run
    /// use bytemuck::NoUninit;
    /// use oxydoras_core::glam::Mat4;
    /// use oxydoras_core::rendering::{GpuMeshes, Skin};
    /// use oxydoras_core::scene::ObjectView;
    ///
    /// /// Dans le shader : `mat4 world_from_object; uint material; Skin skin;`.
    /// #[repr(C)]
    /// #[derive(Clone, Copy, NoUninit)]
    /// struct Object {
    ///     world_from_object: Mat4,
    ///     material: u32,
    ///     skin: Skin,
    ///     padding: u32,
    /// }
    ///
    /// fn describe(object: &ObjectView, material: u32, meshes: &GpuMeshes) -> Object {
    ///     Object { world_from_object: object.world_from_object, material, skin: meshes.skin(object), padding: 0 }
    /// }
    /// ```
    pub fn skin(&self, object: &ObjectView) -> Skin {
        let placed = self.placed.get(object.mesh.index()).and_then(Option::as_ref);
        match (object.joints, placed.and_then(|placed| Some((placed, placed.joints.as_ref()?)))) {
            (Some(bones), Some((placed, joints))) if joints.count <= bones.count => Skin {
                first_joint: bones.first,
                // Le shader compte les sommets depuis le début de leur buffer. Le résultat peut être négatif : l'addition du shader repasse alors par 0.
                vertex_to_joints: joints.range.start.wrapping_sub(placed.vertices.start),
            },
            _ => Skin::RIGID,
        }
    }

    /// Le milieu de la boîte qui contient le mesh, dans son repère. Zéro s'il a été enlevé.
    pub(in crate::rendering) fn middle(&self, mesh: Handle<Mesh>) -> Vec3 {
        self.placed.get(mesh.index()).and_then(Option::as_ref).map_or(Vec3::ZERO, |placed| placed.middle)
    }

    fn place(&mut self, handle: Handle<Mesh>, mesh: &Mesh) {
        let positions = || mesh.vertices.iter().map(|vertex| vertex.position);
        let (min, max) = (positions().reduce(Vec3::min), positions().reduce(Vec3::max));
        let placed = PlacedMesh {
            middle: min.zip(max).map_or(Vec3::ZERO, |(min, max)| min.midpoint(max)),
            vertices: self.vertices.allocator.allocate(mesh.vertices.len() as u32),
            indices: self.indices.allocator.allocate(mesh.indices.len() as u32),
            joints: (!mesh.joints.is_empty()).then(|| PlacedJoints { range: self.joints.allocator.allocate(mesh.joints.len() as u32), count: mesh.joint_count() }),
            is_ready: false,
        };
        // Avec plusieurs threads, les numéros peuvent arriver un peu dans le désordre.
        if self.placed.len() <= handle.index() {
            self.placed.resize_with(handle.index() + 1, || None);
        }
        self.placed[handle.index()] = Some(placed);
    }
}

/// Copie la suite de `content`, tant que le budget de la frame le permet, et compte ce qui est parti. `first` est la place du premier élément dans le
/// buffer. Renvoie le nombre d'octets copiés.
fn copy_part<T: NoUninit>(buffer: &SharedBuffer, frame: &RenderFrame, content: &[T], sent: &mut usize, first: u32) -> Result<u64, VkError> {
    let count = (frame.staging.remaining() as usize / size_of::<T>()).min(content.len() - *sent);
    if count == 0 {
        return Ok(0);
    }
    buffer.copy(frame, &content[*sent..*sent + count], first + *sent as u32)?;
    *sent += count;
    Ok((count * size_of::<T>()) as u64)
}
