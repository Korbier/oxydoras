use std::collections::BTreeMap;
use bytemuck::NoUninit;
use glam::Vec3;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::vk::{VkAccessFlags, VkBufferUsageFlags, VkPipelineStageFlags};
use crate::asset::{Handle, Material, MaterialUpdate, MaterialUpdates};
use crate::render::shared_buffer::{Access, SharedBuffer};
use crate::render::{RenderContext, RenderFrame};

/// Tous les matériaux, dans un seul storage buffer sur le GPU. Chaque objet donne le numéro du sien au shader : changer de matériau ne demande
/// aucune commande, et un seul dessin indirect suffit pour tous.
///
/// Dans le shader, vertex ou fragment, avec `material` donné par [`index`](Self::index) :
///
/// ```glsl
/// struct Material {
///     vec3 base_color;
///     float metallic;
///     vec3 emissive;
///     float roughness;
/// };
///
/// layout(std430, set = 0, binding = 2) readonly buffer Materials {
///     Material materials[];
/// };
/// ```
///
/// Dans le `Renderer` :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::render::{GpuMaterials, RenderFrame};
/// use oxydoras_vulkan::toolkit::descriptor_set::DescriptorSet;
///
/// fn prepare(materials: &mut GpuMaterials, frame: &RenderFrame, frame_set: &DescriptorSet) -> Result<(), GameError> {
///     materials.update(frame)?; // avant `begin_rendering`
///     frame_set.link(2, materials.buffer())?; // à chaque frame : le buffer change quand il grandit
///     let numbers: Vec<u32> = frame.view.objects.iter().map(|object| materials.index(object.material)).collect();
///     // ... les envoyer avec les objets
///     Ok(())
/// }
/// ```
#[derive(Debug)]
pub struct GpuMaterials {
    updates: MaterialUpdates,
    /// Le numéro sur le GPU, à la place donnée par le handle. `None` pour un matériau enlevé.
    placed: Vec<Option<u32>>,
    buffer: SharedBuffer,

    /// Ce qui reste à copier, par numéro. Un matériau changé dix fois depuis la dernière frame n'est copié qu'une fois.
    changes: BTreeMap<u32, MaterialData>,

    /// Voir `GpuMeshes::retired`.
    retired: Vec<Vec<Buffer>>,
}

/// Un matériau, tel que le shader le lit. En GLSL, un `vec3` commence à un multiple de 16 octets : un nombre après chacun remplit le vide.
#[repr(C)]
#[derive(Debug, Clone, Copy, NoUninit)]
struct MaterialData {
    base_color: Vec3,
    metallic: f32,
    emissive: Vec3,
    roughness: f32,
}

impl From<Material> for MaterialData {
    fn from(Material { base_color, metallic, roughness, emissive }: Material) -> Self {
        Self { base_color, metallic, emissive, roughness }
    }
}

const SHADER_READ: Access =
    (VkPipelineStageFlags::from_bits_retain(VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_SHADER_BIT.bits() | VkPipelineStageFlags::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT.bits()), VkAccessFlags::VK_ACCESS_SHADER_READ_BIT);

impl GpuMaterials {
    /// Le buffer grandit seul.
    const INITIAL_MATERIALS: u32 = 256;

    /// Le numéro du matériau magenta, donné à la place de ceux qui ont été enlevés.
    const MISSING: u32 = 0;

    pub fn new(context: &RenderContext, updates: MaterialUpdates) -> Result<Self, VkError> {
        let mut buffer = SharedBuffer::new(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_STORAGE_BUFFER_BIT, SHADER_READ, size_of::<MaterialData>(), Self::INITIAL_MATERIALS)?;
        let missing = buffer.allocator.allocate(1).start;
        debug_assert_eq!(missing, Self::MISSING);
        // Il émet sa couleur : il se voit même sans lumière.
        let magenta = Material { base_color: Vec3::ZERO, emissive: Vec3::new(1.0, 0.0, 1.0), ..Default::default() };
        Ok(Self {
            updates,
            placed: Vec::new(),
            buffer,
            changes: BTreeMap::from([(missing, magenta.into())]),
            retired: (0..context.frames_in_flight).map(|_| Vec::new()).collect(),
        })
    }

    /// Copie sur le GPU les matériaux ajoutés ou changés depuis la dernière frame, et rend la place de ceux qui sont partis.
    ///
    /// À appeler une fois par frame, avant `begin_rendering` : Vulkan interdit les copies pendant le dessin. Ne coûte rien quand rien ne change.
    pub fn update(&mut self, frame: &RenderFrame) -> Result<(), VkError> {
        self.retired[frame.index].clear();

        while let Some(update) = self.updates.next() {
            match update {
                MaterialUpdate::Add(handle, material) => {
                    let index = self.buffer.allocator.allocate(1).start;
                    // Avec plusieurs threads, les numéros peuvent arriver un peu dans le désordre.
                    if self.placed.len() <= handle.index() {
                        self.placed.resize(handle.index() + 1, None);
                    }
                    self.placed[handle.index()] = Some(index);
                    self.changes.insert(index, material.into());
                }
                MaterialUpdate::Set(handle, material) => {
                    if let Some(index) = self.placed.get(handle.index()).copied().flatten() {
                        self.changes.insert(index, material.into());
                    }
                }
                MaterialUpdate::Remove(handle) => {
                    if let Some(index) = self.placed.get_mut(handle.index()).and_then(Option::take) {
                        self.changes.remove(&index);
                        self.buffer.allocator.free(index..index + 1);
                    }
                }
            }
        }
        if self.changes.is_empty() {
            return Ok(());
        }

        // Une frame précédente lit peut-être encore ces matériaux : `begin_copies` attend qu'elle ait fini.
        self.buffer.begin_copies(frame, &mut self.retired[frame.index])?;
        let changes: Vec<_> = std::mem::take(&mut self.changes).into_iter().collect();
        // Ceux qui se suivent partent ensemble.
        for group in changes.chunk_by(|(a, _), (b, _)| a + 1 == *b) {
            let content: Vec<_> = group.iter().map(|(_, material)| *material).collect();
            self.buffer.copy(frame, &content, group[0].0)?;
        }
        self.buffer.end_copies(frame.commands);
        Ok(())
    }

    /// À lier au descriptor set de la frame, après [`update`](Self::update).
    pub fn buffer(&self) -> &Buffer {
        &self.buffer.buffer
    }

    /// La place du matériau dans le tableau du shader. Celle d'un matériau magenta s'il a été enlevé.
    pub fn index(&self, material: Handle<Material>) -> u32 {
        self.placed.get(material.index()).copied().flatten().unwrap_or(Self::MISSING)
    }
}
