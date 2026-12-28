use std::collections::{BTreeMap, HashSet};
use bytemuck::NoUninit;
use glam::Vec3;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::vk::{VkAccessFlags, VkBufferUsageFlags, VkPipelineStageFlags};
use crate::rendering::asset::{Handle, Material, MaterialUpdate, MaterialUpdates, Transparency};
use crate::rendering::gpu::shared_buffer::{Access, SharedBuffer};
use crate::rendering::{GpuTextures, RenderContext, RenderFrame};
use crate::scene::SceneView;

/// Tous les matériaux, dans un seul storage buffer sur le GPU. Chaque objet donne le numéro du sien au shader : changer de matériau ne demande
/// aucune commande, et un seul dessin indirect suffit pour tous.
///
/// Dans le fragment shader, avec `material` donné par [`index`](Self::index) :
///
/// ```glsl
/// #extension GL_EXT_nonuniform_qualifier : require
/// #extension GL_GOOGLE_include_directive : require
/// #define MATERIALS_BINDING 2
/// #include "material.glsl" // dans `oxydoras-core/shaders`
///
/// // Tout ce qu'il faut pour éclairer le pixel, textures comprises :
/// Surface surface = read_surface(material, world_position, world_normal, world_tangent, uv);
/// ```
///
/// Dans le `Renderer` :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::{GpuMaterials, GpuTextures, RenderFrame};
/// use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
///
/// fn prepare(materials: &mut GpuMaterials, textures: &GpuTextures, frame: &RenderFrame, frame_set: &DescriptorSet) -> Result<(), GameError> {
///     materials.update(frame, textures)?; // avant `begin_rendering`, et après `GpuTextures::update`
///     frame_set.link(2, materials.buffer())?; // à chaque frame : le buffer change quand il grandit
///     let numbers: Vec<u32> = frame.view.objects.iter().map(|object| materials.index(object.material)).collect();
///     // ... les envoyer avec les objets
///     Ok(())
/// }
/// ```
#[derive(Debug)]
pub struct GpuMaterials {
    updates: MaterialUpdates,
    /// À la place donnée par le handle.
    placed: Vec<Place>,
    /// Ceux qui attendent une texture.
    waiting: Vec<Handle<Material>>,
    buffer: SharedBuffer,

    /// Ce qui reste à copier, par numéro. Un matériau changé dix fois depuis la dernière frame n'est copié qu'une fois.
    changes: BTreeMap<u32, Material>,

    /// Voir `GpuMeshes::retired`.
    retired: Vec<Vec<Buffer>>,
}

#[derive(Debug, Clone, Copy)]
enum Place {
    /// Pas encore reçu : avec plusieurs threads, les numéros peuvent arriver un peu dans le désordre.
    Unknown,
    Placed(PlacedMaterial),
    Removed,
}

#[derive(Debug, Clone, Copy)]
struct PlacedMaterial {
    /// Son numéro sur le GPU.
    index: u32,
    /// Ce que le GPU en connaît.
    shown: Material,
    /// `shown` a toutes ses textures. Le reste ensuite, même si le jeu change le matériau.
    is_ready: bool,
    /// Ce qui remplacera `shown` quand ses textures seront là.
    next: Option<Material>,
}

/// Un matériau, tel que le shader le lit. Même disposition que `Material` dans `material.glsl`. En GLSL, un `vec3` commence à un multiple de 16 octets : un nombre après chacun remplit le vide. La taille
/// totale est elle aussi un multiple de 16.
#[repr(C)]
#[derive(Debug, Clone, Copy, NoUninit)]
struct MaterialData {
    base_color: Vec3,
    metallic: f32,
    emissive: Vec3,
    roughness: f32,
    base_color_texture: u32,
    normal_map: u32,
    surface_texture: u32,
    emissive_texture: u32,
    /// `OPAQUE`, `CUTOUT` ou `BLENDED` dans `material.glsl`.
    transparency: u32,
    /// Le seuil de la découpe, ou l'opacité du mélange.
    transparency_value: f32,
    padding: [u32; 2],
}

impl MaterialData {
    fn new(
        Material {
            base_color,
            base_color_texture,
            normal_map,
            surface_texture,
            metallic,
            roughness,
            emissive,
            emissive_texture,
            transparency,
            double_sided: _,
        }: Material,
        textures: &GpuTextures,
    ) -> Self {
        let (transparency, transparency_value) = match transparency {
            Transparency::Opaque => (0, 1.0),
            Transparency::Cutout { threshold } => (1, threshold),
            Transparency::Blended { opacity } => (2, opacity),
        };
        Self {
            base_color,
            metallic,
            emissive,
            roughness,
            base_color_texture: textures.index(base_color_texture),
            normal_map: textures.normal_map_index(normal_map),
            surface_texture: textures.surface_texture_index(surface_texture),
            emissive_texture: textures.index(emissive_texture),
            transparency,
            transparency_value,
            padding: [0; 2],
        }
    }
}

/// Remplace un matériau enlevé. Il émet sa couleur : il se voit même sans lumière.
fn magenta() -> Material {
    Material { base_color: Vec3::ZERO, emissive: Vec3::new(1.0, 0.0, 1.0), ..Default::default() }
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
        Ok(Self {
            updates,
            placed: Vec::new(),
            waiting: Vec::new(),
            buffer,
            changes: BTreeMap::from([(missing, magenta())]),
            retired: (0..context.frames_in_flight).map(|_| Vec::new()).collect(),
        })
    }

    /// Copie sur le GPU les matériaux ajoutés ou changés depuis la dernière frame, et rend la place de ceux qui sont partis. Demande les
    /// textures que les objets de la vue attendent, si elles sont seulement déclarées.
    ///
    /// À appeler une fois par frame, après [`GpuTextures::update`] et avant `begin_rendering` : Vulkan interdit les copies pendant le dessin.
    /// Ne coûte rien quand rien ne change.
    pub fn update(&mut self, frame: &RenderFrame, textures: &GpuTextures) -> Result<(), VkError> {
        self.retired[frame.index].clear();

        while let Some(update) = self.updates.next() {
            match update {
                MaterialUpdate::Add(handle, material) => {
                    let index = self.buffer.allocator.allocate(1).start;
                    if self.placed.len() <= handle.index() {
                        self.placed.resize(handle.index() + 1, Place::Unknown);
                    }
                    self.placed[handle.index()] = Place::Placed(PlacedMaterial { index, shown: material, is_ready: false, next: None });
                    self.waiting.push(handle);
                    self.changes.insert(index, material);
                }
                MaterialUpdate::Set(handle, material) => {
                    if let Some(Place::Placed(placed)) = self.placed.get_mut(handle.index()) {
                        // Déjà dans la liste s'il attend encore.
                        if placed.is_ready && placed.next.is_none() {
                            self.waiting.push(handle);
                        }
                        placed.next = Some(material);
                    }
                }
                MaterialUpdate::Remove(handle) => {
                    let Some(place) = self.placed.get_mut(handle.index()) else { continue };
                    if let Place::Placed(PlacedMaterial { index, .. }) = std::mem::replace(place, Place::Removed) {
                        self.changes.remove(&index);
                        self.buffer.allocator.free(index..index + 1);
                    }
                }
            }
        }
        self.request_missing(frame.view);
        self.show_complete_materials(textures);
        // Une texture enlevée rend son numéro, qui servira à une autre : plus aucun matériau ne doit le citer.
        if !textures.changed().is_empty() {
            let changed: HashSet<_> = textures.changed().iter().copied().collect();
            for place in &self.placed {
                if let Place::Placed(PlacedMaterial { index, shown, .. }) = place
                    && shown.textures().any(|texture| changed.contains(&texture))
                {
                    self.changes.insert(*index, *shown);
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
            let content: Vec<_> = group.iter().map(|(_, material)| MaterialData::new(*material, textures)).collect();
            self.buffer.copy(frame, &content, group[0].0)?;
        }
        self.buffer.end_copies(frame.commands);
        Ok(())
    }

    /// Demande les textures qui manquent aux objets de la vue, et mesure leur distance pour la priorité.
    fn request_missing(&self, view: &SceneView) {
        if self.waiting.is_empty() {
            return;
        }
        for object in &view.objects {
            if self.placed(object.material).is_some_and(|placed| !placed.is_ready || placed.next.is_some()) {
                self.updates.materials.request_seen(object.material, view.camera_distance(object.position()));
            }
        }
    }

    /// Montre les matériaux dont toutes les textures sont arrivées.
    fn show_complete_materials(&mut self, textures: &GpuTextures) {
        let Self { placed, waiting, changes, updates, .. } = self;
        waiting.retain(|handle| {
            // Enlevé entre-temps : il n'attend plus.
            let Place::Placed(material) = &mut placed[handle.index()] else { return false };
            if !material.next.as_ref().unwrap_or(&material.shown).textures().all(|texture| textures.is_settled(texture)) {
                return true;
            }
            if let Some(next) = material.next.take() {
                material.shown = next;
                changes.insert(material.index, next);
            }
            material.is_ready = true;
            updates.tracker.finish(handle.index());
            false
        });
    }

    /// Toutes ses textures sont là : les objets qui le portent peuvent être dessinés. Vrai aussi pour un matériau enlevé, qui se dessine en magenta.
    /// [`GpuMeshes::draw_objects`](crate::rendering::GpuMeshes::draw_objects) et [`SortedObjects`](crate::rendering::SortedObjects) en tiennent compte.
    pub fn is_ready(&self, material: Handle<Material>) -> bool {
        match self.placed.get(material.index()) {
            Some(Place::Placed(placed)) => placed.is_ready,
            Some(Place::Removed) => true,
            Some(Place::Unknown) | None => false,
        }
    }

    /// À lier au descriptor set de la frame, après [`update`](Self::update).
    pub fn buffer(&self) -> &Buffer {
        &self.buffer.buffer
    }

    /// La place du matériau dans le tableau du shader. Celle d'un matériau magenta s'il a été enlevé.
    pub fn index(&self, material: Handle<Material>) -> u32 {
        self.placed(material).map_or(Self::MISSING, |placed| placed.index)
    }

    /// Le contenu de ce matériau, tel qu'il est dessiné.
    pub(in crate::rendering) fn description(&self, material: Handle<Material>) -> Material {
        self.placed(material).map_or_else(magenta, |placed| placed.shown)
    }

    fn placed(&self, material: Handle<Material>) -> Option<&PlacedMaterial> {
        match self.placed.get(material.index()) {
            Some(Place::Placed(placed)) => Some(placed),
            _ => None,
        }
    }
}
