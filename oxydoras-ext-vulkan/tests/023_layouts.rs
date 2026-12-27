//! Exemple : préparer des images pour leur prochain usage avec `transition_image_layout`.
//!
//! La validation de synchronisation vérifie ici chaque barrière. Un seul test par fichier : il active cette validation avec une
//! variable d'environnement, avant de charger Vulkan. Les fautes sont signalées à la fin, quand `context` est détruit.

mod common;

use common::ToolkitContext;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkAttachmentLoadOp, VkCommandBufferLevel, VkFormat, VkImageLayout};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkImageUsageFlags, VkPipelineStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkExtent2D, VkExtent3D};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::queue::{PresentStatus, SubmitDescription};
use oxydoras_ext_vulkan::toolkit::context::surface::Surface;
use oxydoras_ext_vulkan::toolkit::image::image_resource::ImageResource;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};
use oxydoras_ext_vulkan::toolkit::sync::semaphore::Semaphore;

const SIZE: u32 = 64;
const BACKGROUND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

const COLOR: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
const SHADER_READ: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
const DEPTH: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL;
const DEPTH_READ: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL;
const PRESENT: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR;

#[test]
fn prepares_each_image_for_its_next_usage() -> Result<(), VkError> {
    // SAFETY: c'est le seul test de ce programme, et rien n'a encore lancé d'autre thread qui lirait l'environnement.
    unsafe { std::env::set_var("VK_LAYER_ENABLES", "VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT") };

    let context = ToolkitContext::with_surface()?;
    color(&context)?;
    depth(&context)?;
    if let Some(surface) = &context.surface {
        swapchain(&context, surface)?;
    }
    Ok(())
}

fn create_image(context: &ToolkitContext, format: VkFormat, usage: VkImageUsageFlags) -> Result<Image, VkError> {
    let description = ImageDescription { format, extent: VkExtent3D::new(SIZE, SIZE, 1), usage, ..Default::default() };
    Image::new(&context.device, &description, MemoryAccess::Gpu)
}

/// Une image dessinée, lue par un shader, puis complétée sans être effacée.
fn color(context: &ToolkitContext) -> Result<(), VkError> {
    let image = create_image(context, VkFormat::VK_FORMAT_R8G8B8A8_UNORM, VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT)?;
    let view = image.image_view()?.handle();
    let size = VkExtent2D::new(SIZE, SIZE);

    context.execute(|commands| {
        assert_eq!(image.current_layout(), VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED);
        commands.transition_image_layout(&image, COLOR);
        commands.begin_rendering(&size, None, &[VkRenderingAttachmentInfo::color(view, BACKGROUND)]);
        commands.end_rendering();
        commands.transition_image_layout(&image, SHADER_READ);

        // Deux passes de suite, dans la même disposition.
        for _ in 0..2 {
            commands.transition_image_layout(&image, COLOR);
            commands.begin_rendering(&size, None, &[VkRenderingAttachmentInfo::color(view, BACKGROUND).load_op(VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_LOAD)]);
            commands.end_rendering();
        }
        commands.transition_image_layout(&image, SHADER_READ);
        Ok(())
    })?;
    assert_eq!(image.current_layout(), SHADER_READ);
    Ok(())
}

/// Une profondeur écrite, relue en lecture seule (un skybox, par exemple), puis réécrite à la frame suivante.
fn depth(context: &ToolkitContext) -> Result<(), VkError> {
    let image = create_image(context, VkFormat::VK_FORMAT_D32_SFLOAT, VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT)?;
    let view = image.image_view()?.handle();
    let size = VkExtent2D::new(SIZE, SIZE);

    context.execute(|commands| {
        for _ in 0..2 {
            commands.transition_image_layout(&image, DEPTH);
            commands.begin_rendering(&size, Some(VkRenderingAttachmentInfo::depth(view)), &[]);
            commands.end_rendering();

            commands.transition_image_layout(&image, DEPTH_READ);
            commands.begin_rendering(&size, Some(VkRenderingAttachmentInfo::depth(view).image_layout(DEPTH_READ).load_op(VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_LOAD)), &[]);
            commands.end_rendering();
        }
        Ok(())
    })
}

/// Assez de frames pour revoir chaque image du swapchain : à la seconde fois, elle revient de la présentation.
fn swapchain(context: &ToolkitContext, surface: &Surface) -> Result<(), VkError> {
    let device = &context.device;
    let description = SwapChainDescription { width: SIZE, height: SIZE, vsync: true, old_swap_chain: None };
    let swap_chain = SwapChain::new(device, surface, &description)?;
    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(context.family))?;
    let commands = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    let acquired = Semaphore::new(device)?;
    let mut already_presented = 0;

    for _ in 0..swap_chain.images().len() * 2 {
        let index = swap_chain.acquire(&acquired)?.expect("une surface sans fenêtre ne change pas");
        let image = swap_chain.image(index);
        already_presented += usize::from(image.current_layout() == PRESENT);

        commands.begin()?;
        commands.transition_image_layout(image, COLOR);
        commands.begin_rendering(&swap_chain.extent2d(), None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), BACKGROUND)]);
        commands.end_rendering();
        commands.transition_image_layout(image, PRESENT);
        commands.end()?;

        let submission = SubmitDescription {
            command_buffers: &[&commands],
            wait_semaphores: &[(&acquired, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)],
            signal_semaphores: &[image.present_semaphore()],
        };
        device.graphic_queue().submit(&submission, None)?;
        assert_eq!(device.present_queue().present(&swap_chain, index)?, PresentStatus::UpToDate);

        // Un moteur préparerait déjà la frame suivante. Ici, attendre évite de gérer plusieurs sémaphores : voir `029_frames.rs`.
        device.wait_idle()?;
    }

    assert!(already_presented > 0, "aucune image n'est revenue de la présentation");
    Ok(())
}
