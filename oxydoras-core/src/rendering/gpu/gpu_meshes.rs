use std::ops::Range;
use glam::Vec3;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::vk::{VkAccessFlags, VkBufferUsageFlags, VkIndexType, VkPipelineStageFlags};
use crate::rendering::asset::{Handle, MeshUpdate, MeshUpdates};
use crate::rendering::mesh::{Mesh, Vertex};
use crate::rendering::gpu::draw_list::DrawList;
use crate::rendering::gpu::shared_buffer::{Access, SharedBuffer};
use crate::rendering::{RenderContext, RenderFrame};

/// Tous les meshes, dans deux grands buffers sur le GPU : un pour les sommets, un pour les indices.
///
/// Les lier une fois suffit pour dessiner n'importe quel mesh. C'est aussi la condition du dessin indirect, où une seule commande dessine des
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
///         self.meshes.draw(frame, 0, frame.view.objects.iter().map(|object| object.mesh))?;
///         Ok(())
///     }
/// }
/// ```
#[derive(Debug)]
pub struct GpuMeshes {
    updates: MeshUpdates,
    /// À la place donnée par le handle. `None` pour un mesh enlevé.
    placed: Vec<Option<PlacedMesh>>,
    vertices: SharedBuffer,
    indices: SharedBuffer,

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
    middle: Vec3,
}

/// Le dessin lit les sommets et les indices à la même étape.
const DRAW_READ: Access = (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::from_bits_retain(VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT.bits() | VkAccessFlags::VK_ACCESS_INDEX_READ_BIT.bits()));

impl GpuMeshes {
    /// Les deux buffers grandissent seuls. Au départ, de quoi ranger une centaine de formes simples.
    const INITIAL_VERTICES: u32 = 32 * 1024;
    const INITIAL_INDICES: u32 = 128 * 1024;

    pub fn new(context: &RenderContext, updates: MeshUpdates) -> Result<Self, VkError> {
        Ok(Self {
            updates,
            placed: Vec::new(),
            vertices: SharedBuffer::new(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, DRAW_READ, size_of::<Vertex>(), Self::INITIAL_VERTICES)?,
            indices: SharedBuffer::new(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, DRAW_READ, size_of::<u32>(), Self::INITIAL_INDICES)?,
            retired: (0..context.frames_in_flight).map(|_| Vec::new()).collect(),
        })
    }

    /// Copie sur le GPU les meshes arrivés depuis la dernière frame, et rend la place de ceux qui sont partis.
    ///
    /// À appeler une fois par frame, avant `begin_rendering` : Vulkan interdit les copies pendant le dessin. Ne coûte rien quand rien ne change.
    pub fn update(&mut self, frame: &RenderFrame) -> Result<(), VkError> {
        self.retired[frame.index].clear();

        let mut added = Vec::new();
        while let Some(update) = self.updates.next() {
            match update {
                MeshUpdate::Add(handle, mesh) => {
                    self.place(handle, &mesh);
                    added.push((handle, mesh));
                }
                MeshUpdate::Remove(handle) => {
                    // La place peut resservir tout de suite, même si une frame précédente la lit encore : les copies attendent sa fin, grâce à
                    // la barrière de `SharedBuffer::begin_copies`.
                    if let Some(mesh) = self.placed.get_mut(handle.index()).and_then(Option::take) {
                        self.vertices.allocator.free(mesh.vertices);
                        self.indices.allocator.free(mesh.indices);
                    }
                }
            }
        }
        // Un mesh ajouté puis enlevé avant d'être dessiné n'a plus de place.
        added.retain(|(handle, _)| self.placed[handle.index()].is_some());
        if added.is_empty() {
            return Ok(());
        }

        // Toutes les places sont connues : chaque buffer grandit une fois au plus.
        let retired = &mut self.retired[frame.index];
        self.vertices.begin_copies(frame, retired)?;
        self.indices.begin_copies(frame, retired)?;
        for (handle, mesh) in &added {
            if let Some(placed) = &self.placed[handle.index()] {
                self.vertices.copy(frame, &mesh.vertices, placed.vertices.start)?;
                self.indices.copy(frame, &mesh.indices, placed.indices.start)?;
            }
        }
        self.vertices.end_copies(frame.commands);
        self.indices.end_copies(frame.commands);
        Ok(())
    }

    /// Dessine un objet par mesh de la liste, dans cet ordre, avec le pipeline et les descriptor sets déjà liés.
    ///
    /// Le shader trouve le numéro de l'objet dans `gl_InstanceIndex` : `first_object` pour le premier, puis un de plus à chaque fois. Avec
    /// plusieurs pipelines, un appel pour chacun, où `first_object` est le nombre d'objets déjà dessinés : [`SortedObjects`](crate::rendering::SortedObjects) le fait. Un objet dont le mesh a été enlevé
    /// n'est pas dessiné, mais il garde son numéro.
    ///
    /// Une seule commande indirecte dessine le tout, si le GPU sait le faire. Sinon, il en faut une par mesh. Dans les deux cas, les objets
    /// qui ont le même mesh coûtent moins cher quand ils se suivent : trier la liste par mesh, sauf si l'ordre compte.
    pub fn draw(&self, frame: &RenderFrame, first_object: u32, meshes: impl IntoIterator<Item = Handle<Mesh>>) -> Result<(), VkError> {
        let mut draws = DrawList::default();
        for (object, mesh) in (first_object..).zip(meshes) {
            if let Some(range) = self.range(mesh) {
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

    /// `None` si le mesh a été enlevé : ne pas dessiner l'objet.
    pub fn range(&self, mesh: Handle<Mesh>) -> Option<MeshRange> {
        let placed = self.placed.get(mesh.index())?.as_ref()?;
        Some(MeshRange {
            first_index: placed.indices.start,
            index_count: placed.indices.end - placed.indices.start,
            vertex_offset: placed.vertices.start as i32,
        })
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
        };
        // Avec plusieurs threads, les numéros peuvent arriver un peu dans le désordre.
        if self.placed.len() <= handle.index() {
            self.placed.resize_with(handle.index() + 1, || None);
        }
        self.placed[handle.index()] = Some(placed);
    }
}
