use std::ops::Range;
use bytemuck::NoUninit;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_vulkan::toolkit::context::device::Device;
use oxydoras_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_vulkan::toolkit::vk::{VkAccessFlags, VkBufferCopy, VkBufferUsageFlags, VkIndexType, VkPipelineStageFlags};
use tracing::trace;
use crate::asset::{Handle, MeshUpdate, MeshUpdates};
use crate::mesh::{Mesh, Vertex};
use crate::render::draw_list::DrawList;
use crate::render::range_allocator::RangeAllocator;
use crate::render::{FrameSlice, RenderContext, RenderFrame};

/// Tous les meshes, dans deux grands buffers sur le GPU : un pour les sommets, un pour les indices.
///
/// Les lier une fois suffit pour dessiner n'importe quel mesh. C'est aussi la condition du dessin indirect, où une seule commande dessine des
/// objets différents : elle ne peut pas changer de buffer en route.
///
/// ```no_run
/// use oxydoras_core::asset::MeshUpdates;
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::render::{GpuMeshes, RenderContext, RenderFrame, Renderer};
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
}

impl GpuMeshes {
    /// Les deux buffers grandissent seuls. Au départ, de quoi ranger une centaine de formes simples.
    const INITIAL_VERTICES: u32 = 32 * 1024;
    const INITIAL_INDICES: u32 = 128 * 1024;

    pub fn new(context: &RenderContext, updates: MeshUpdates) -> Result<Self, VkError> {
        Ok(Self {
            updates,
            placed: Vec::new(),
            vertices: SharedBuffer::new(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, size_of::<Vertex>(), Self::INITIAL_VERTICES)?,
            indices: SharedBuffer::new(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, size_of::<u32>(), Self::INITIAL_INDICES)?,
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
    /// plusieurs pipelines, un appel pour chacun, où `first_object` est le nombre d'objets déjà dessinés. Un objet dont le mesh a été enlevé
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

    fn place(&mut self, handle: Handle<Mesh>, mesh: &Mesh) {
        let placed = PlacedMesh {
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

type Access = (VkPipelineStageFlags, VkAccessFlags);

/// Le dessin lit les sommets et les indices à la même étape.
const DRAW_READ: Access = (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::from_bits_retain(VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT.bits() | VkAccessFlags::VK_ACCESS_INDEX_READ_BIT.bits()));
const COPY_WRITE: Access = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
const COPY_READ: Access = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT);

/// Un des deux grands buffers. Les places se comptent en éléments : des sommets ou des indices.
#[derive(Debug)]
struct SharedBuffer {
    buffer: Buffer,
    usage: VkBufferUsageFlags,
    /// La taille d'un élément, en octets.
    stride: u64,
    allocator: RangeAllocator,
}

impl SharedBuffer {
    fn new(device: &Device, usage: VkBufferUsageFlags, stride: usize, capacity: u32) -> Result<Self, VkError> {
        // `TRANSFER_SRC` : quand il est trop petit, son contenu est copié dans le suivant.
        let usage = usage | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT;
        let stride = stride as u64;
        Ok(Self {
            buffer: Buffer::new(device, &BufferDescription::new(u64::from(capacity) * stride, usage), MemoryAccess::Gpu)?,
            usage,
            stride,
            allocator: RangeAllocator::new(capacity),
        })
    }

    /// Agrandit le buffer si les nouvelles places le demandent, puis attend que plus personne ne s'en serve.
    fn begin_copies(&mut self, frame: &RenderFrame, retired: &mut Vec<Buffer>) -> Result<(), VkError> {
        let commands = frame.commands;
        let needed = u64::from(self.allocator.capacity()) * self.stride;
        if needed > self.buffer.size() {
            let larger = Buffer::new(frame.arena.device, &BufferDescription::new(needed, self.usage), MemoryAccess::Gpu)?;
            trace!("Meshes : buffer agrandi à {} Kio", needed / 1024);
            commands.buffer_barrier(&self.buffer, COPY_WRITE, COPY_READ);
            commands.transfer_buffer_to_buffer(&self.buffer, &larger, &VkBufferCopy { size: self.buffer.size(), ..Default::default() })?;
            retired.push(std::mem::replace(&mut self.buffer, larger));
        }
        // Les dessins des frames précédentes, et la copie juste au-dessus.
        commands.buffer_barrier(&self.buffer, (DRAW_READ.0 | COPY_WRITE.0, DRAW_READ.1 | COPY_WRITE.1), COPY_WRITE);
        Ok(())
    }

    /// Passe par l'arène de la frame : le CPU ne peut pas toujours écrire dans la mémoire du GPU.
    fn copy<T: NoUninit>(&self, frame: &RenderFrame, content: &[T], first: u32) -> Result<(), VkError> {
        let FrameSlice { buffer, offset, size } = frame.arena.push(content)?;
        frame.commands.transfer_buffer_to_buffer(buffer, &self.buffer, &VkBufferCopy { src_offset: offset, dst_offset: u64::from(first) * self.stride, size })
    }

    fn end_copies(&self, commands: &CommandBuffer) {
        commands.buffer_barrier(&self.buffer, COPY_WRITE, DRAW_READ);
    }
}
