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
    /// Les textures arrivées ou parties pendant cette frame : les matériaux qui les citent sont à refaire.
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
    /// Pas encore reçue : avec plusieurs threads, un matériau peut arriver avant sa texture.
    Waiting,
    Ready(u32, TextureKind, Image),
    Removed,
}

impl GpuTextures {
    /// La taille du tableau. Au-delà, une texture est remplacée par du magenta.
    pub const MAX_TEXTURES: u32 = 4096;

    /// Une texture blanche, pour les matériaux qui n'en ont pas : multiplier par du blanc ne change rien, et le shader n'a pas de cas à part.
    const WHITE: u32 = 0;

    /// Une texture magenta, à la place de celles qui ont été enlevées.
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

    /// Copie sur le GPU les textures ajoutées depuis la dernière frame, et rend la place de celles qui sont parties.
    ///
    /// À appeler une fois par frame, avant `begin_rendering` et avant [`GpuMaterials::update`](crate::rendering::GpuMaterials::update).
    pub fn update(&mut self, frame: &RenderFrame) -> Result<(), VkError> {
        // Les frames qui lisaient ces images sont finies : leurs numéros peuvent resservir.
        self.free.extend(self.retired[frame.index].drain(..).map(|(index, _)| index));
        self.changed.clear();

        if self.defaults.is_empty() {
            for (index, (color, kind)) in (0..).zip(Self::DEFAULTS) {
                let image = self.upload(frame, index, &[Texture { width: 1, height: 1, pixels: vec![color], kind }])?;
                self.defaults.push(image);
            }
        }

        while let Some(update) = self.updates.next() {
            match update {
                TextureUpdate::Add(handle, levels) => {
                    let place = match self.allocate() {
                        Some(index) => Place::Ready(index, levels[0].kind, self.upload(frame, index, &levels)?),
                        None => {
                            error!("{handle:?} n'a pas de place : {} textures au plus, à libérer avec `Textures::remove`", Self::MAX_TEXTURES);
                            Place::Removed
                        }
                    };
                    if self.places.len() <= handle.index() {
                        self.places.resize_with(handle.index() + 1, || Place::Waiting);
                    }
                    self.places[handle.index()] = place;
                    self.changed.push(handle);
                }
                TextureUpdate::Remove(handle) => {
                    if let Some(place) = self.places.get_mut(handle.index())
                        && let Place::Ready(index, _, image) = std::mem::replace(place, Place::Removed)
                    {
                        self.retired[frame.index].push((index, image));
                        self.changed.push(handle);
                    }
                }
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

    /// Crée l'image, y copie ses niveaux de mipmap, et la met dans le tableau. Aucune frame en cours ne lit `index`.
    fn upload(&self, frame: &RenderFrame, index: u32, levels: &[Texture]) -> Result<Image, VkError> {
        let image = create_image(frame.staging.device, levels)?;
        frame.commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);
        for (mip_level, level) in (0..).zip(levels) {
            let slice = frame.staging.push(&level.pixels)?;
            let region = BufferImageRegion { buffer_offset: slice.offset, row_count: level.height, mip_level, ..Default::default() };
            frame.commands.transfer_buffer_to_image_region(slice.buffer, &image, &region)?;
        }
        frame.commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
        self.set.link_array(0, index, &DescriptorResource::texture(&image, &self.sampler)?)?;
        Ok(image)
    }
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
