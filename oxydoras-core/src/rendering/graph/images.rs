use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::image::image_resource::ImageResource;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkExtent2D, VkExtent3D, VkFormat, VkImageUsageFlags, VkNonDispatchableHandle};
use tracing::trace;
use crate::rendering::{RenderContext, RenderFrame};

/// Désigne une image d'un [`RenderGraph`](crate::rendering::graph::RenderGraph), sans la contenir : elle est recréée quand la fenêtre change de
/// taille. Se donne aux passes qui la lisent ou l'écrivent, et n'a de sens que pour ce graphe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphImage {
    index: usize,
    format: VkFormat,
    /// 2 pour une image deux fois moins large et deux fois moins haute que la fenêtre.
    divisor: u32,
}

impl GraphImage {
    /// À donner au pipeline qui dessine dedans.
    pub fn format(self) -> VkFormat {
        self.format
    }

    /// Une image de profondeur, ou de couleur ?
    pub fn is_depth(self) -> bool {
        self.format.has_depth_component()
    }

    pub(super) fn has_same_size(self, other: Self) -> bool {
        self.divisor == other.divisor
    }

    /// Sa taille dans une fenêtre de cette taille. Jamais nulle : Vulkan l'interdit.
    pub(super) fn size_in(self, window: VkExtent2D) -> VkExtent2D {
        VkExtent2D::new((window.width() / self.divisor).max(1), (window.height() / self.divisor).max(1))
    }
}

/// Les images du graphe. Les deux premières viennent de la frame, les autres sont créées ici.
#[derive(Debug)]
pub(super) struct Images {
    entries: Vec<Entry>,
    size: VkExtent2D,
    /// Les images remplacées que le GPU lit peut-être encore, par frame en vol. Voir `GpuMeshes::retired`.
    retired: Vec<Vec<Image>>,
}

#[derive(Debug)]
struct Entry {
    name: &'static str,
    id: GraphImage,
    background: [f32; 4],
    /// `None` pour les images de la frame, et avant la première.
    image: Option<Image>,
}

impl Images {
    const WINDOW: usize = 0;
    const DEPTH: usize = 1;

    pub(super) fn new(context: &RenderContext) -> Self {
        let mut images = Self {
            entries: Vec::new(),
            size: VkExtent2D::default(),
            retired: (0..context.frames_in_flight).map(|_| Vec::new()).collect(),
        };
        images.add("fenêtre", context.format, 1);
        images.add("profondeur", context.depth_format, 1);
        images
    }

    pub(super) fn add(&mut self, name: &'static str, format: VkFormat, divisor: u32) -> GraphImage {
        let id = GraphImage { index: self.entries.len(), format, divisor: divisor.max(1) };
        self.entries.push(Entry { name, id, background: [0.0, 0.0, 0.0, 1.0], image: None });
        id
    }

    pub(super) fn window(&self) -> GraphImage {
        self.entries[Self::WINDOW].id
    }

    pub(super) fn depth(&self) -> GraphImage {
        self.entries[Self::DEPTH].id
    }

    pub(super) fn name(&self, id: GraphImage) -> &'static str {
        self.entries[id.index].name
    }

    pub(super) fn background(&self, id: GraphImage) -> [f32; 4] {
        self.entries[id.index].background
    }

    pub(super) fn set_background(&mut self, id: GraphImage, background: [f32; 4]) {
        self.entries[id.index].background = background;
    }

    /// Les images de la frame ne se lisent pas dans un shader : elles sont créées pour être dessinées seulement.
    pub(super) fn can_be_read(&self, id: GraphImage) -> bool {
        id.index != Self::WINDOW && id.index != Self::DEPTH
    }

    /// Crée les images qui manquent, et celles qui n'ont plus la taille de la fenêtre.
    pub(super) fn prepare(&mut self, frame: &RenderFrame) -> Result<(), VkError> {
        let retired = &mut self.retired[frame.index];
        retired.clear();
        if (self.size.width(), self.size.height()) != (frame.size.width(), frame.size.height()) {
            retired.extend(self.entries.iter_mut().filter_map(|entry| entry.image.take()));
            self.size = frame.size;
        }
        for entry in self.entries.iter_mut().skip(Self::DEPTH + 1).filter(|entry| entry.image.is_none()) {
            let size = entry.id.size_in(self.size);
            trace!("Render graph : image « {} » de {} × {}", entry.name, size.width(), size.height());
            entry.image = Some(create_image(frame.staging.device, entry.id, size)?);
        }
        Ok(())
    }

    /// Une image créée par le graphe. `None` avant la première frame.
    pub(super) fn get(&self, id: GraphImage) -> Option<&Image> {
        self.entries[id.index].image.as_ref()
    }

    /// L'image et sa vue, qu'elle vienne du graphe ou de la frame. [`prepare`](Self::prepare) a déjà créé celles du graphe.
    pub(super) fn resolve<'a>(&'a self, frame: &RenderFrame<'a>, id: GraphImage) -> Result<(&'a dyn ImageResource, VkNonDispatchableHandle), VkError> {
        let image = match id.index {
            Self::WINDOW => return Ok((frame.image, frame.image.image_view_handle())),
            Self::DEPTH => frame.depth,
            _ => self.get(id).expect("créée par `prepare`"),
        };
        Ok((image, image.image_view()?.handle()))
    }
}

fn create_image(device: &Device, id: GraphImage, size: VkExtent2D) -> Result<Image, VkError> {
    let attachment = if id.is_depth() {
        VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT
    } else {
        VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT
    };
    let usage = attachment | VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT;
    Image::new(device, &ImageDescription { format: id.format, extent: VkExtent3D::from(size), usage, ..Default::default() }, MemoryAccess::Gpu)
}
