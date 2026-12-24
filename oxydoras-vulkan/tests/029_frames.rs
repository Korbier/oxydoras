//! Exemple : tout créer avec le `Context` de toolkit, puis enchaîner les frames comme un moteur.
//!
//! Le CPU prépare une frame pendant que le GPU dessine la précédente : chaque frame en vol a son command buffer, son sémaphore
//! d'acquisition et sa fence. `boucle` montre aussi quoi faire quand la fenêtre change de taille ou est réduite.
//!
//! La surface vient de `VK_EXT_headless_surface` : elle se comporte comme une fenêtre, mais n'affiche rien. Les tests sont
//! ignorés si le pilote ne la propose pas.

mod commun;

use std::ffi::{CStr, c_void};
use std::sync::{Arc, Mutex};

use commun::{EXT_HEADLESS_SURFACE_NAME, charger_vulkan, creer_surface_sans_fenetre, extension_disponible};
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkImageLayout};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkPipelineStageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBool32;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::queue::{PresentStatus, SubmitDescription};
use oxydoras_vulkan::toolkit::context::{Context, ContextDescription};
use oxydoras_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};
use oxydoras_vulkan::wrappers::{RawDebuggerDescription, RawFence, RawFenceDescription, RawInstance, RawSemaphore, RawSurface};

const FRAMES_EN_VOL: u32 = 2;
const FOND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn recevoir(_: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, donnees: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
    let message = unsafe { CStr::from_ptr((*donnees).p_message) };
    if let Ok(mut messages) = MESSAGES.lock() {
        messages.push(message.to_string_lossy().into_owned());
    }
    VkBool32::VK_FALSE
}

fn creer_surface(instance: &Arc<RawInstance>) -> Result<RawSurface, VkError> {
    // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
    unsafe { RawSurface::from_handle(instance, creer_surface_sans_fenetre(instance.vulkan(), &instance.handle())) }
}

/// `None` si le pilote ne propose pas de surface sans fenêtre.
fn creer_contexte(debugger: Option<RawDebuggerDescription>) -> Result<Option<Context>, VkError> {
    let vulkan = charger_vulkan();
    if !extension_disponible(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
        return Ok(None);
    }

    let description = ContextDescription {
        application_name: c"test des frames",
        application_version: 1,
        surface_extensions: &[VkName::new(EXT_HEADLESS_SURFACE_NAME)],
        device: DeviceDescription { use_dynamic_rendering: true, ..Default::default() },
        debugger,
    };
    Context::new(&vulkan, &description, creer_surface).map(Some)
}

/// Ce que le CPU réutilise d'une frame à l'autre, une fois que le GPU a fini.
struct Frame {
    commandes: CommandBuffer,
    acquise: RawSemaphore,
    terminee: RawFence,
}

impl Frame {
    fn new(device: &Device, command_pool: &CommandPool) -> Result<Self, VkError> {
        Ok(Self {
            commandes: command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?,
            acquise: RawSemaphore::new(device.raw())?,
            terminee: RawFence::new(device.raw(), &RawFenceDescription { signaled: true })?,
        })
    }

    /// Dessine et présente une image. `false` : il faut recréer le swapchain.
    fn dessiner(&self, device: &Device, swap_chain: &SwapChain) -> Result<bool, VkError> {
        // 1. Attendre que le GPU ait fini la dernière frame qui utilisait ces objets.
        self.terminee.wait_for(u64::MAX)?;

        // 2. Sans image, rien ne sera envoyé : ne pas toucher à la fence, sinon personne ne la signalerait plus.
        let Some(index) = swap_chain.acquire(&self.acquise)? else { return Ok(false) };
        self.terminee.reset()?;
        let image = swap_chain.image(index);

        // 3. Dessiner. L'image n'est accessible qu'une fois `acquise` signalé.
        self.commandes.begin()?;
        self.commandes.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        self.commandes.begin_rendering(&swap_chain.extent2d(), None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), FOND)]);
        self.commandes.end_rendering();
        self.commandes.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        self.commandes.end()?;

        let envoi = SubmitDescription {
            command_buffers: &[&self.commandes],
            wait_semaphores: &[(&self.acquise, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)],
            signal_semaphores: &[image.present_semaphore()],
        };
        device.graphic_queue().submit(&envoi, Some(&self.terminee))?;

        // 4. Présenter, sans attendre la fin du dessin : la présentation attend `present_semaphore`.
        Ok(device.present_queue().present(swap_chain, index)? == PresentStatus::UpToDate)
    }
}

#[test]
fn enchaine_les_frames_et_suit_la_fenetre() -> Result<(), VkError> {
    // SAFETY: `recevoir` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let Some(contexte) = creer_contexte(Some(unsafe { RawDebuggerDescription::new(recevoir) }))? else {
        return Ok(());
    };
    let device = contexte.device();

    let description = SwapChainDescription { width: 64, height: 64, vsync: true, frame_count: FRAMES_EN_VOL, old_swap_chain: None };
    let mut swap_chain = SwapChain::new(device, contexte.surface(), &description)?;

    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(device.graphic_queue().queue_family_index()))?;
    let frames = (0..FRAMES_EN_VOL).map(|_| Frame::new(device, &command_pool)).collect::<Result<Vec<_>, _>>()?;

    // Assez de frames pour revoir plusieurs fois chaque image, avant et après chaque changement de la fenêtre.
    let boucle = |swap_chain: &SwapChain| -> Result<(), VkError> {
        for numero in 0..swap_chain.images().len() * 3 {
            assert!(frames[numero % frames.len()].dessiner(device, swap_chain)?);
        }
        Ok(())
    };
    boucle(&swap_chain)?;

    // La fenêtre change de taille. `recreate` attend le GPU : les frames en vol n'ont rien à faire.
    swap_chain.recreate(device, 128, 96)?;
    assert_eq!((swap_chain.extent2d().width(), swap_chain.extent2d().height()), (128, 96));
    boucle(&swap_chain)?;

    // Fenêtre réduite : on ne dessine plus. Le swapchain reste valable jusqu'à la réouverture.
    assert!(matches!(swap_chain.recreate(device, 0, 0), Err(VkError::SwapChainZeroExtent)));
    boucle(&swap_chain)?;
    swap_chain.recreate(device, 64, 64)?;
    boucle(&swap_chain)?;

    // Un swapchain remplacé ne donne plus d'image : la frame est sautée, et rien n'est envoyé au GPU.
    let nouveau = SwapChain::new(device, contexte.surface(), &SwapChainDescription { old_swap_chain: Some(&swap_chain), ..description })?;
    assert!(!frames[0].dessiner(device, &swap_chain)?);
    assert!(!frames[0].dessiner(device, &swap_chain)?);
    device.raw().wait_idle()?;
    drop(nouveau);

    // Il peut quand même être recréé, comme après un échec, et le dessin reprend avec les mêmes frames.
    swap_chain.recreate(device, 64, 64)?;
    boucle(&swap_chain)?;

    device.raw().wait_idle()?;
    drop((frames, command_pool, swap_chain));
    drop(contexte);
    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

/// Un programme distribué : ni debugger, ni validation layers, donc pas besoin du SDK Vulkan.
#[test]
fn se_passe_du_debugger() -> Result<(), VkError> {
    let Some(contexte) = creer_contexte(None)? else { return Ok(()) };
    assert!(contexte.raw_debugger().is_none());
    assert!(contexte.raw_instance().vulkan().ext_debug_utils().is_err());
    Ok(())
}
