//! Dessiner dans une petite image, puis la relire. Pour les tests qui vérifient des pixels.

use std::rc::Rc;

use oxydoras_core::rendering::asset::{AssetUpdates, Assets};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::rendering::{Presenter, PresenterDescription, RenderContext, RenderFrame, Renderer, Staging};
use oxydoras_core::scene::{ObjectView, SceneView};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{
    VkAccessFlags, VkBufferImageCopy, VkBufferUsageFlags, VkExtent2D, VkExtent3D, VkFormat, VkHandle, VkImageAspectFlags, VkImageLayout, VkImageSubresourceLayers, VkImageUsageFlags, VkPipelineStageFlags, VkRenderingAttachmentInfo, VkVulkan,
};

use crate::common::vulkan::{copy_image_to_buffer, load_vulkan};
use crate::common::{assert_no_validation_message, create_context_with};

pub const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;

/// L'image où le `Renderer` du test dessine.
pub struct Picture {
    // Pour relire l'image, avec une fonction que toolkit n'a pas.
    vulkan: VkVulkan,
    instance: VkHandle,

    image: Image,
    result: Rc<Buffer>,
}

impl Picture {
    fn new(context: &RenderContext, instance: VkHandle, size: VkExtent2D, result: Rc<Buffer>) -> Result<Self, VkError> {
        let usage = VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
        let image = Image::new(context.device, &ImageDescription { format: FORMAT, extent: VkExtent3D::from(size), usage, ..Default::default() }, MemoryAccess::Gpu)?;
        Ok(Self { vulkan: load_vulkan(), instance, image, result })
    }

    /// Commence à dessiner, sur un fond noir.
    pub fn begin(&self, frame: &RenderFrame) -> Result<(), VkError> {
        let RenderFrame { commands, size, .. } = frame;
        commands.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(size, None, &[VkRenderingAttachmentInfo::color(self.image.image_view()?.handle(), [0.0; 4])]);
        commands.set_viewport_and_scissor(size);
        Ok(())
    }

    /// Finit de dessiner, et copie l'image là où le test la lira.
    pub fn end(&self, frame: &RenderFrame) {
        let RenderFrame { commands, size, .. } = frame;
        commands.end_rendering();

        commands.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::from(*size),
            ..Default::default()
        };
        copy_image_to_buffer(&self.vulkan, &self.instance, &commands.handle(), self.image.handle(), self.result.handle(), &region);
        let copied = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
        let next = (copied.0 | VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, copied.1 | VkAccessFlags::VK_ACCESS_HOST_READ_BIT);
        commands.buffer_barrier(&self.result, copied, next);
    }
}

/// Comme [`draw_views`], pour un test qui ne change que les objets.
#[allow(dead_code)]
pub fn draw_picture<R: Renderer + 'static>(
    device: DeviceDescription,
    size: (u32, u32),
    create: impl FnOnce(&RenderContext, AssetUpdates, Picture) -> Result<R, GameError> + 'static,
    play: impl FnOnce(&Assets, &mut dyn FnMut(&[ObjectView]) -> Result<(), CoreError>) -> Result<(), CoreError>,
) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    draw_views(device, size, create, |assets, draw| play(assets, &mut |objects| draw(&SceneView { objects: objects.to_vec(), ..Default::default() })))
}

/// Laisse `play` dessiner autant de frames qu'il veut, puis renvoie les pixels de la dernière, ligne par ligne. `None` sans surface de test.
pub fn draw_views<R: Renderer + 'static>(
    device: DeviceDescription,
    size: (u32, u32),
    create: impl FnOnce(&RenderContext, AssetUpdates, Picture) -> Result<R, GameError> + 'static,
    play: impl FnOnce(&Assets, &mut dyn FnMut(&SceneView) -> Result<(), CoreError>) -> Result<(), CoreError>,
) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    draw_views_with_budget(device, size, Staging::DEFAULT_BUDGET, create, play)
}

/// La même chose, en choisissant ce que chaque frame peut envoyer au GPU, en octets.
pub fn draw_views_with_budget<R: Renderer + 'static>(
    device: DeviceDescription,
    (width, height): (u32, u32),
    upload_budget: u64,
    create: impl FnOnce(&RenderContext, AssetUpdates, Picture) -> Result<R, GameError> + 'static,
    play: impl FnOnce(&Assets, &mut dyn FnMut(&SceneView) -> Result<(), CoreError>) -> Result<(), CoreError>,
) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    let Some(context) = create_context_with(device)? else { return Ok(None) };
    let instance = context.instance().raw().handle();
    let mut result = Buffer::new(context.device(), &BufferDescription::new(u64::from(width * height * 4), VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
    result.map()?;
    let result = Rc::new(result);
    let destination = result.clone();

    let (assets, updates) = Assets::new();
    let description = PresenterDescription { width, height, vsync: true, frames_in_flight: 2 };
    let create = move |context: &RenderContext| -> Result<Box<dyn Renderer>, GameError> {
        let picture = Picture::new(context, instance, VkExtent2D::new(width, height), destination)?;
        Ok(Box::new(create(context, updates, picture)?))
    };
    let mut presenter = Presenter::new(context, &description, Box::new(create))?.with_upload_budget(upload_budget);
    play(&assets, &mut |view| presenter.draw(width, height, view))?;
    drop(presenter); // attend le GPU
    assert_no_validation_message();
    Ok(Some(result.read()?.as_chunks::<4>().0.to_vec()))
}
