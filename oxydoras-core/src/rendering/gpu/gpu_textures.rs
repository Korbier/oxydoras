use std::collections::VecDeque;
use std::ops::Range;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::BufferImageRegion;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::DescriptorResource;
use oxydoras_ext_vulkan::toolkit::image::sampler::{Sampler, SamplerDescription};
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorPoolSize, VkDescriptorSetLayoutBinding, VkDescriptorType, VkExtent3D, VkFormat, VkImageLayout, VkImageUsageFlags, VkShaderStageFlags};
use tracing::{error, warn};
use crate::rendering::asset::{Handle, Texture, TextureKind, TextureUpdate, TextureUpdates};
use crate::rendering::{RenderContext, RenderFrame};

/// Toutes les textures, dans un seul tableau que lit le fragment shader. Chaque matériau y donne le numéro de la sienne : changer de texture ne
/// demande aucune commande, et un seul dessin indirect suffit pour tous les objets. C'est ce qu'on appelle le bindless.
///
/// Le tableau a son propre descriptor set, commun à toutes les frames. Dans le fragment shader, `material.glsl` le déclare et le lit : voir
/// [`GpuMaterials`](crate::rendering::GpuMaterials).
///
/// Dans le `Renderer`, donner [`set_layout`](Self::set_layout) au `PipelineLayout`, puis à chaque frame :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::{GpuMaterials, GpuTextures, RenderFrame};
/// use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
/// use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::PipelineLayout;
///
/// fn prepare(textures: &mut GpuTextures, materials: &mut GpuMaterials, frame: &RenderFrame) -> Result<(), GameError> {
///     textures.update(frame)?; // avant `begin_rendering`, et avant les matériaux
///     materials.update(frame, textures)?;
///     Ok(())
/// }
///
/// fn bind(textures: &GpuTextures, frame: &RenderFrame, layout: &PipelineLayout, frame_set: &DescriptorSet) {
///     frame.commands.bind_graphic_descriptor_sets(layout, 0, &[frame_set, textures.set()], &[]);
/// }
/// ```
#[derive(Debug)]
pub struct GpuTextures {
    updates: TextureUpdates,
    /// À la place donnée par le handle.
    places: Vec<Place>,
    /// Celles qui ne sont pas encore copiées en entier. Triées à chaque frame, la plus pressée d'abord.
    uploads: VecDeque<TextureUpload>,
    /// Les textures devenues prêtes ou parties pendant cette frame : les matériaux qui les citent sont à refaire.
    changed: Vec<Handle<Texture>>,

    /// Les numéros du tableau à réutiliser, et le premier qui n'a jamais servi.
    free: Vec<u32>,
    next: u32,

    /// Les images enlevées que le GPU lit peut-être encore, avec leur numéro, par frame en vol. Voir `GpuMeshes::retired`.
    retired: Vec<Vec<(u32, Image)>>,

    /// Les textures `WHITE`, `MISSING` et `FLAT`, vides jusqu'à la première frame.
    defaults: Vec<Image>,

    sampler: Sampler,
    set_layout: DescriptorSetLayout,
    set: DescriptorSet,
}

#[derive(Debug)]
enum Place {
    /// Pas encore prête, ou même pas encore reçue : avec plusieurs threads, un matériau peut arriver avant sa texture.
    Waiting,
    Ready(u32, TextureKind, Image),
    /// Ou en échec, et alors le jeu peut la redemander.
    Removed,
}

/// Une texture en cours de copie, reprise à chaque frame là où elle s'était arrêtée.
#[derive(Debug)]
struct TextureUpload {
    handle: Handle<Texture>,
    /// Tous les niveaux de mipmap.
    levels: Vec<Texture>,
    /// Son numéro dans le tableau et son image, à partir du premier morceau. Le shader ne connaît pas encore ce numéro.
    started: Option<(u32, Image)>,

    /// Le prochain morceau à copier.
    level: usize,
    row: u32,
}

impl GpuTextures {
    /// La taille du tableau. Au-delà, une texture est remplacée par du magenta.
    pub const MAX_TEXTURES: u32 = 4096;

    /// Une texture blanche, pour les matériaux qui n'en ont pas : multiplier par du blanc ne change rien, et le shader n'a pas de cas à part.
    const WHITE: u32 = 0;

    /// Une texture magenta, à la place de celles qui sont illisibles ou enlevées.
    const MISSING: u32 = 1;

    /// Une normal map sans relief, pour les matériaux qui n'en ont pas.
    const FLAT: u32 = 2;

    const DEFAULTS: [([u8; 4], TextureKind); 3] = [([255; 4], TextureKind::Color), ([255, 0, 255, 255], TextureKind::Color), ([128, 128, 255, 255], TextureKind::Data)];

    /// Le GPU doit avoir été choisi avec `use_bindless_descriptor`, ce que fait [`Application`](crate::application::Application).
    pub fn new(context: &RenderContext, updates: TextureUpdates) -> Result<Self, VkError> {
        let device = context.device;
        let descriptor_type = VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
        let binding = VkDescriptorSetLayoutBinding::new(0, descriptor_type, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT).descriptor_count(Self::MAX_TEXTURES);
        let set_layout = DescriptorSetLayout::bindless(device, &[binding])?;
        let pool_sizes = [VkDescriptorPoolSize { descriptor_type, descriptor_count: Self::MAX_TEXTURES }];
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription { max_sets: 1, pool_sizes: &pool_sizes, update_after_bind: true })?;
        Ok(Self {
            updates,
            places: Vec::new(),
            uploads: VecDeque::new(),
            changed: Vec::new(),
            free: Vec::new(),
            next: Self::DEFAULTS.len() as u32,
            retired: (0..context.frames_in_flight).map(|_| Vec::new()).collect(),
            defaults: Vec::new(),
            // Filtrée, avec les mipmaps, et répétée quand les coordonnées sortent de 0 à 1.
            sampler: Sampler::new(device, &SamplerDescription::default())?,
            set: pool.allocate_descriptor_set(&set_layout)?,
            set_layout,
        })
    }

    /// Copie sur le GPU les textures en attente, la plus pressée d'abord, autant que le budget de la frame le permet, et rend la place de celles qui sont parties.
    ///
    /// À appeler une fois par frame, avant `begin_rendering` et avant [`GpuMaterials::update`](crate::rendering::GpuMaterials::update).
    pub fn update(&mut self, frame: &RenderFrame) -> Result<(), VkError> {
        // Les frames qui lisaient ces images sont finies : leurs numéros peuvent resservir.
        self.free.extend(self.retired[frame.index].drain(..).map(|(index, _)| index));
        self.changed.clear();

        if self.defaults.is_empty() {
            for (index, (color, kind)) in (0..).zip(Self::DEFAULTS) {
                let texture = Texture { width: 1, height: 1, pixels: vec![color], kind };
                let image = create_image(frame.staging.device, std::slice::from_ref(&texture))?;
                begin_copies(frame, &image);
                copy_rows(frame, &image, &texture, 0, 0..1)?;
                self.show(frame, index, &image)?;
                self.defaults.push(image);
            }
        }

        while let Some(update) = self.updates.next() {
            match update {
                TextureUpdate::Add(handle, levels) => {
                    if self.places.len() <= handle.index() {
                        self.places.resize_with(handle.index() + 1, || Place::Waiting);
                    }
                    self.uploads.push_back(TextureUpload { handle, levels, started: None, level: 0, row: 0 });
                }
                TextureUpdate::Remove(handle) => {
                    // Peut-être jamais reçue, si elle est illisible : les matériaux qui l'attendent doivent le savoir.
                    if self.places.len() <= handle.index() {
                        self.places.resize_with(handle.index() + 1, || Place::Waiting);
                    }
                    let removed = match std::mem::replace(&mut self.places[handle.index()], Place::Removed) {
                        Place::Ready(index, _, image) => Some((index, image)),
                        // Peut-être à moitié copiée : le GPU y écrit encore. Une texture en échec peut l'être aussi, si le jeu l'a redemandée.
                        Place::Waiting | Place::Removed => self.uploads.iter().position(|upload| upload.handle == handle).and_then(|position| self.uploads.remove(position)).and_then(|upload| upload.started),
                    };
                    self.retired[frame.index].extend(removed);
                    self.changed.push(handle);
                }
            }
        }
        self.continue_uploads(frame)
    }

    /// Reprend les copies là où elles en étaient, jusqu'à la fin de la file ou du budget.
    fn continue_uploads(&mut self, frame: &RenderFrame) -> Result<(), VkError> {
        self.uploads.make_contiguous().sort_by_cached_key(|upload| self.updates.tracker.rank(upload.handle.index()));
        while let Some(mut upload) = self.uploads.pop_front() {
            let handle = upload.handle;
            if upload.started.is_none() {
                let Some(index) = self.allocate() else {
                    error!("{handle:?} n'a pas de place : {} textures au plus, à libérer avec `Textures::remove`", Self::MAX_TEXTURES);
                    self.updates.tracker.fail(handle.index());
                    self.places[handle.index()] = Place::Removed;
                    self.changed.push(handle);
                    continue;
                };
                upload.started = Some((index, create_image(frame.staging.device, &upload.levels)?));
            }
            let bytes = upload.advance(frame)?;
            if bytes > 0 {
                self.updates.tracker.advance(handle.index(), bytes);
            }
            if upload.level < upload.levels.len() {
                self.uploads.push_front(upload);
                break; // le budget est épuisé
            }
            if let Some((index, image)) = upload.started {
                // Les copies sont dans cette même frame, avant les dessins : elle peut déjà s'en servir.
                self.show(frame, index, &image)?;
                self.updates.tracker.finish(handle.index());
                self.places[handle.index()] = Place::Ready(index, upload.levels[0].kind, image);
                self.changed.push(handle);
            }
        }
        Ok(())
    }

    /// À donner au `PipelineLayout`.
    pub fn set_layout(&self) -> &DescriptorSetLayout {
        &self.set_layout
    }

    /// Le tableau, à lier avant de dessiner. Le même pour toutes les frames.
    pub fn set(&self) -> &DescriptorSet {
        &self.set
    }

    /// La place de la texture dans le tableau du shader. `None` donne une texture blanche, et une texture enlevée du magenta.
    pub fn index(&self, texture: Option<Handle<Texture>>) -> u32 {
        let Some(texture) = texture else { return Self::WHITE };
        match self.places.get(texture.index()) {
            Some(Place::Ready(index, ..)) => *index,
            Some(Place::Removed) => Self::MISSING,
            Some(Place::Waiting) | None => Self::WHITE,
        }
    }

    /// Comme [`index`](Self::index), pour une normal map : `None` donne une surface sans relief.
    pub fn normal_map_index(&self, texture: Option<Handle<Texture>>) -> u32 {
        self.data_index(texture, Self::FLAT, "de normal map : son relief")
    }

    /// Comme [`index`](Self::index), pour la [`surface_texture`](crate::rendering::asset::Material::surface_texture) d'un matériau.
    pub fn surface_texture_index(&self, texture: Option<Handle<Texture>>) -> u32 {
        self.data_index(texture, Self::WHITE, "de texture de surface : son aspect")
    }

    /// `default` remplace une texture absente. `usage` complète le message donné pour une texture de couleurs.
    fn data_index(&self, texture: Option<Handle<Texture>>, default: u32, usage: &str) -> u32 {
        let Some(texture) = texture else { return default };
        match self.places.get(texture.index()) {
            Some(Place::Ready(index, kind, _)) => {
                if *kind == TextureKind::Color {
                    warn!("{texture:?} contient des couleurs, mais sert {usage} sera faux. Lui donner `TextureKind::Data`");
                }
                *index
            }
            Some(Place::Removed) => Self::MISSING,
            Some(Place::Waiting) | None => default,
        }
    }

    /// Prête, ou enlevée : un matériau n'a plus à l'attendre.
    pub(in crate::rendering) fn is_settled(&self, texture: Handle<Texture>) -> bool {
        matches!(self.places.get(texture.index()), Some(Place::Ready(..) | Place::Removed))
    }

    pub(in crate::rendering) fn changed(&self) -> &[Handle<Texture>] {
        &self.changed
    }

    fn allocate(&mut self) -> Option<u32> {
        self.free.pop().or_else(|| {
            let index = self.next;
            (index < Self::MAX_TEXTURES).then(|| {
                self.next += 1;
                index
            })
        })
    }

    /// Met dans le tableau une image dont toutes les copies sont faites. Aucune frame en cours ne lit `index`.
    fn show(&self, frame: &RenderFrame, index: u32, image: &Image) -> Result<(), VkError> {
        frame.commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
        self.set.link_array(0, index, &DescriptorResource::texture(image, &self.sampler)?)
    }
}

impl TextureUpload {
    /// Copie des lignes entières, tant que le budget de la frame le permet. Renvoie le nombre d'octets copiés. La texture est complète quand `level`
    /// atteint la fin des niveaux.
    fn advance(&mut self, frame: &RenderFrame) -> Result<u64, VkError> {
        let Some((_, image)) = &self.started else { return Ok(0) };
        begin_copies(frame, image);
        let mut bytes = 0;
        while let Some(level) = self.levels.get(self.level) {
            let row_size = u64::from(level.width) * size_of::<[u8; 4]>() as u64;
            let count = (frame.staging.remaining() / row_size).min(u64::from(level.height - self.row)) as u32;
            if count == 0 {
                break;
            }
            copy_rows(frame, image, level, self.level as u32, self.row..self.row + count)?;
            bytes += u64::from(count) * row_size;
            self.row += count;
            if self.row == level.height {
                (self.level, self.row) = (self.level + 1, 0);
            }
        }
        Ok(bytes)
    }
}

/// À chaque frame où l'image reçoit des copies, même si elle en a déjà reçu : la commande les fait attendre celles de la frame précédente.
fn begin_copies(frame: &RenderFrame, image: &Image) {
    frame.commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);
}

/// Copie des lignes d'un niveau de mipmap.
fn copy_rows(frame: &RenderFrame, image: &Image, level: &Texture, mip_level: u32, rows: Range<u32>) -> Result<(), VkError> {
    let slice = frame.staging.push(&level.pixels[(rows.start * level.width) as usize..(rows.end * level.width) as usize])?;
    let region = BufferImageRegion {
        buffer_offset: slice.offset,
        first_row: rows.start,
        row_count: rows.len() as u32,
        mip_level,
        ..Default::default()
    };
    frame.commands.transfer_buffer_to_image_region(slice.buffer, image, &region)
}

fn create_image(device: &Device, levels: &[Texture]) -> Result<Image, VkError> {
    let description = ImageDescription {
        format: match levels[0].kind {
            TextureKind::Color => VkFormat::VK_FORMAT_R8G8B8A8_SRGB,
            TextureKind::Data => VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
        },
        extent: VkExtent3D::new(levels[0].width, levels[0].height, 1),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT,
        mip_levels: levels.len() as u32,
        ..Default::default()
    };
    Image::new(device, &description, MemoryAccess::Gpu)
}
