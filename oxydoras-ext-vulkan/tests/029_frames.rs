//! Exemple : tout créer avec le `Context` de toolkit, puis enchaîner les frames comme un moteur.
//!
//! Le CPU prépare une frame pendant que le GPU dessine la précédente : chaque frame en vol a son command buffer, son sémaphore
//! d'acquisition et sa fence. `run_frames` montre aussi quoi faire quand la fenêtre change de taille ou est réduite.
//!
//! La surface vient de `VK_EXT_headless_surface` : elle se comporte comme une fenêtre, mais n'affiche rien. Les tests sont
//! ignorés si le pilote ne la propose pas.

mod common;

use std::ffi::{CStr, c_void};
use std::sync::Mutex;

use common::{EXT_HEADLESS_SURFACE_NAME, load_vulkan, create_headless_surface, extension_available};
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkImageLayout};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::VkPipelineStageFlags;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkBool32;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_ext_vulkan::toolkit::context::instance::{DebuggerDescription, Instance};
use oxydoras_ext_vulkan::toolkit::context::queue::{PresentStatus, SubmitDescription};
use oxydoras_ext_vulkan::toolkit::context::surface::Surface;
use oxydoras_ext_vulkan::toolkit::context::{Context, ContextDescription};
use oxydoras_ext_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};
use oxydoras_ext_vulkan::toolkit::sync::fence::{Fence, FenceDescription};
use oxydoras_ext_vulkan::toolkit::sync::semaphore::Semaphore;

const FRAMES_IN_FLIGHT: u32 = 2;
const BACKGROUND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(_: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
    let message = unsafe { CStr::from_ptr((*data).p_message) };
    if let Ok(mut messages) = MESSAGES.lock() {
        messages.push(message.to_string_lossy().into_owned());
    }
    VkBool32::VK_FALSE
}

fn create_surface(instance: &Instance) -> Result<Surface, VkError> {
    // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
    unsafe { Surface::from_handle(instance, create_headless_surface(instance.raw().vulkan(), &instance.raw().handle())) }
}

/// `None` si le pilote ne propose pas de surface sans fenêtre.
fn create_context(debugger: Option<DebuggerDescription>) -> Result<Option<Context>, VkError> {
    let vulkan = load_vulkan();
    if !extension_available(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
        return Ok(None);
    }

    let description = ContextDescription {
        application_name: c"test des frames",
        application_version: 1,
        surface_extensions: &[VkName::new(EXT_HEADLESS_SURFACE_NAME)],
        device: DeviceDescription::default(),
        debugger,
    };
    Context::new(&vulkan, &description, create_surface).map(Some)
}

/// Ce que le CPU réutilise d'une frame à l'autre, une fois que le GPU a fini.
struct Frame {
    commands: CommandBuffer,
    acquired: Semaphore,
    finished: Fence,
}

impl Frame {
    fn new(device: &Device, command_pool: &CommandPool) -> Result<Self, VkError> {
        Ok(Self {
            commands: command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?,
            acquired: Semaphore::new(device)?,
            finished: Fence::new(device, &FenceDescription { signaled: true })?,
        })
    }

    /// Dessine et présente une image. `false` : il faut recréer le swapchain.
    fn draw(&self, device: &Device, swap_chain: &SwapChain) -> Result<bool, VkError> {
        // 1. Attendre que le GPU ait fini la dernière frame qui utilisait ces objets.
        self.finished.wait_for(u64::MAX)?;

        // 2. Sans image, rien ne sera envoyé : ne pas toucher à la fence, sinon personne ne la signalerait plus.
        let Some(index) = swap_chain.acquire(&self.acquired)? else { return Ok(false) };
        self.finished.reset()?;
        let image = swap_chain.image(index);

        // 3. Dessiner. L'image n'est accessible qu'une fois `acquired` signalé.
        self.commands.begin()?;
        self.commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        self.commands.begin_rendering(&swap_chain.extent2d(), None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), BACKGROUND)]);
        self.commands.end_rendering();
        self.commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        self.commands.end()?;

        let submission = SubmitDescription {
            command_buffers: &[&self.commands],
            wait_semaphores: &[(&self.acquired, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)],
            signal_semaphores: &[image.present_semaphore()],
        };
        device.graphic_queue().submit(&submission, Some(&self.finished))?;

        // 4. Présenter, sans attendre la fin du dessin : la présentation attend `present_semaphore`.
        Ok(device.present_queue().present(swap_chain, index)? == PresentStatus::UpToDate)
    }
}

#[test]
fn chains_the_frames_and_follows_the_window() -> Result<(), VkError> {
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let Some(context) = create_context(Some(unsafe { DebuggerDescription::new(receive) }))? else {
        return Ok(());
    };
    let device = context.device();

    let description = SwapChainDescription { width: 64, height: 64, vsync: true, old_swap_chain: None };
    let mut swap_chain = SwapChain::new(device, context.surface(), &description)?;

    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(device.graphic_queue().queue_family_index()))?;
    let frames = (0..FRAMES_IN_FLIGHT).map(|_| Frame::new(device, &command_pool)).collect::<Result<Vec<_>, _>>()?;

    // Assez de frames pour revoir plusieurs fois chaque image, avant et après chaque changement de la fenêtre.
    let run_frames = |swap_chain: &SwapChain| -> Result<(), VkError> {
        for frame_number in 0..swap_chain.images().len() * 3 {
            assert!(frames[frame_number % frames.len()].draw(device, swap_chain)?);
        }
        Ok(())
    };
    run_frames(&swap_chain)?;

    // La fenêtre change de taille. `recreate` attend le GPU : les frames en vol n'ont rien à faire.
    swap_chain.recreate(device, 128, 96)?;
    assert_eq!((swap_chain.extent2d().width(), swap_chain.extent2d().height()), (128, 96));
    run_frames(&swap_chain)?;

    // Fenêtre réduite : on ne dessine plus. Le swapchain reste valable jusqu'à la réouverture.
    assert!(matches!(swap_chain.recreate(device, 0, 0), Err(VkError::SwapChainZeroExtent)));
    run_frames(&swap_chain)?;
    swap_chain.recreate(device, 64, 64)?;
    run_frames(&swap_chain)?;

    // Un swapchain remplacé ne donne plus d'image : la frame est sautée, et rien n'est envoyé au GPU.
    let replacement = SwapChain::new(device, context.surface(), &SwapChainDescription { old_swap_chain: Some(&swap_chain), ..description })?;
    assert!(!frames[0].draw(device, &swap_chain)?);
    assert!(!frames[0].draw(device, &swap_chain)?);
    device.wait_idle()?;
    drop(replacement);

    // Il peut quand même être recréé, comme après un échec, et le dessin reprend avec les mêmes frames.
    swap_chain.recreate(device, 64, 64)?;
    run_frames(&swap_chain)?;

    device.wait_idle()?;
    drop((frames, command_pool, swap_chain));
    drop(context);
    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

/// Un programme distribué : ni debugger, ni validation layers, donc pas besoin du SDK Vulkan.
#[test]
fn works_without_the_debugger() -> Result<(), VkError> {
    let Some(context) = create_context(None)? else { return Ok(()) };
    assert!(context.instance().raw_debugger().is_none());
    assert!(context.instance().raw().vulkan().ext_debug_utils().is_err());
    Ok(())
}
