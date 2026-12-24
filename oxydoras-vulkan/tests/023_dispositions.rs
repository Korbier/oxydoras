//! Exemple : préparer des images pour leur prochain usage avec `transition_image_layout`.
//!
//! La validation de synchronisation vérifie ici chaque barrière. Un seul test par fichier : il active cette validation avec une
//! variable d'environnement, avant de charger Vulkan. Les fautes sont signalées à la fin, quand `contexte` est détruit.

mod commun;

use commun::ContexteToolkit;
use oxydoras_vulkan::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkAttachmentLoadOp, VkCommandBufferLevel, VkFormat, VkImageLayout};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkImageUsageFlags, VkPipelineStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkExtent2D, VkExtent3D};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::toolkit::image_resource::ImageResource;
use oxydoras_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};
use oxydoras_vulkan::wrappers::{MemoryAccess, RawImageDescription, RawSemaphore, RawSurface};
use std::sync::Arc;

const TAILLE: u32 = 64;
const FOND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

const COULEUR: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
const LECTURE: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
const PROFONDEUR: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL;
const PROFONDEUR_LECTURE: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL;
const PRESENTATION: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR;

#[test]
fn prepare_chaque_image_pour_son_prochain_usage() -> Result<(), VkError> {
    // SAFETY: c'est le seul test de ce programme, et rien n'a encore lancé d'autre thread qui lirait l'environnement.
    unsafe { std::env::set_var("VK_LAYER_ENABLES", "VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT") };

    let contexte = ContexteToolkit::avec_surface()?;
    couleur(&contexte)?;
    profondeur(&contexte)?;
    if let Some(surface) = &contexte.surface {
        swapchain(&contexte, surface)?;
    }
    Ok(())
}

fn creer_image(contexte: &ContexteToolkit, format: VkFormat, usage: VkImageUsageFlags) -> Result<Image, VkError> {
    let description = RawImageDescription { format, extent: VkExtent3D::new(TAILLE, TAILLE, 1), usage, ..Default::default() };
    Image::new(&contexte.device, &description, MemoryAccess::Gpu)
}

/// Une image dessinée, lue par un shader, puis complétée sans être effacée.
fn couleur(contexte: &ContexteToolkit) -> Result<(), VkError> {
    let image = creer_image(contexte, VkFormat::VK_FORMAT_R8G8B8A8_UNORM, VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT)?;
    let vue = image.raw_image_view()?.handle();
    let taille = VkExtent2D::new(TAILLE, TAILLE);

    contexte.executer(|commandes| {
        assert_eq!(image.current_layout(), VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED);
        commandes.transition_image_layout(&image, COULEUR);
        commandes.begin_rendering(&taille, None, &[VkRenderingAttachmentInfo::color(vue, FOND)]);
        commandes.end_rendering();
        commandes.transition_image_layout(&image, LECTURE);

        // Deux passes de suite, dans la même disposition.
        for _ in 0..2 {
            commandes.transition_image_layout(&image, COULEUR);
            commandes.begin_rendering(&taille, None, &[VkRenderingAttachmentInfo::color(vue, FOND).load_op(VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_LOAD)]);
            commandes.end_rendering();
        }
        commandes.transition_image_layout(&image, LECTURE);
        Ok(())
    })?;
    assert_eq!(image.current_layout(), LECTURE);
    Ok(())
}

/// Une profondeur écrite, relue en lecture seule (un skybox, par exemple), puis réécrite à la frame suivante.
fn profondeur(contexte: &ContexteToolkit) -> Result<(), VkError> {
    let image = creer_image(contexte, VkFormat::VK_FORMAT_D32_SFLOAT, VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT)?;
    let vue = image.raw_image_view()?.handle();
    let taille = VkExtent2D::new(TAILLE, TAILLE);

    contexte.executer(|commandes| {
        for _ in 0..2 {
            commandes.transition_image_layout(&image, PROFONDEUR);
            commandes.begin_rendering(&taille, Some(VkRenderingAttachmentInfo::depth(vue)), &[]);
            commandes.end_rendering();

            commandes.transition_image_layout(&image, PROFONDEUR_LECTURE);
            commandes.begin_rendering(&taille, Some(VkRenderingAttachmentInfo::depth(vue).image_layout(PROFONDEUR_LECTURE).load_op(VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_LOAD)), &[]);
            commandes.end_rendering();
        }
        Ok(())
    })
}

/// Assez de frames pour revoir chaque image du swapchain : à la seconde fois, elle revient de la présentation.
///
/// L'acquisition, l'envoi avec sémaphores et la présentation passent encore par le binding.
fn swapchain(contexte: &ContexteToolkit, surface: &Arc<RawSurface>) -> Result<(), VkError> {
    let device = &contexte.device;
    let description = SwapChainDescription {
        width: TAILLE,
        height: TAILLE,
        vsync: true,
        frame_count: 2,
        present_queue_family: contexte.famille,
        graphic_queue_family: contexte.famille,
        old_swap_chain: None,
    };
    let swap_chain = SwapChain::new(device, surface, &description)?;
    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(contexte.famille))?;
    let commandes = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    let (acquise, prete) = (RawSemaphore::new(device.raw())?, RawSemaphore::new(device.raw())?);

    let khr_swapchain = device.raw().vulkan().khr_swapchain()?;
    let queue = device.raw_graphic_queue().handle();
    let mut deja_presentees = 0;

    for _ in 0..swap_chain.images().len() * 2 {
        let mut index = 0;
        // SAFETY: le swapchain est valide, et la frame précédente a rendu le sémaphore : voir `wait_idle` plus bas.
        unsafe { khr_swapchain.vk_acquire_next_image_khr(&device.raw().handle(), swap_chain.handle(), u64::MAX, acquise.handle(), VkNonDispatchableHandle::null(), &mut index) }.into_result()?;
        let image = swap_chain.image(index as usize);
        deja_presentees += usize::from(image.current_layout() == PRESENTATION);

        commandes.begin()?;
        commandes.transition_image_layout(image, COULEUR);
        commandes.begin_rendering(&swap_chain.extent2d(), None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), FOND)]);
        commandes.end_rendering();
        commandes.transition_image_layout(image, PRESENTATION);
        commandes.end()?;

        let (attendus, signales, command_buffers) = ([acquise.handle()], [prete.handle()], [commandes.handle()]);
        let etapes = [VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT];
        let envoi = VkSubmitInfo::default().wait_semaphores(&attendus, &etapes).command_buffers(&command_buffers).signal_semaphores(&signales);
        let (swapchains, indices) = ([swap_chain.handle()], [index]);
        let presentation = VkPresentInfoKHR::default().wait_semaphores(&signales).swapchains(&swapchains, &indices);
        // SAFETY: les commandes sont enregistrées, et tous ces objets vivent jusqu'au `wait_idle`.
        unsafe {
            device.raw().vulkan().v1_0().vk_queue_submit(&queue, &[envoi], VkNonDispatchableHandle::null()).into_result()?;
            khr_swapchain.vk_queue_present_khr(&queue, &presentation).into_result()?;
        }
        // Un moteur préparerait déjà la frame suivante. Ici, attendre évite de gérer plusieurs sémaphores.
        device.raw().wait_idle()?;
    }

    assert!(deja_presentees > 0, "aucune image n'est revenue de la présentation");
    Ok(())
}
