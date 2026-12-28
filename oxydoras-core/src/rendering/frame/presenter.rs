use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::Context;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::context::queue::{PresentStatus, SubmitDescription};
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};
use oxydoras_ext_vulkan::toolkit::sync::fence::{Fence, FenceDescription};
use oxydoras_ext_vulkan::toolkit::sync::semaphore::Semaphore;
use oxydoras_ext_vulkan::toolkit::vk::{VkCommandBufferLevel, VkExtent2D, VkExtent3D, VkFormat, VkImageLayout, VkImageUsageFlags, VkPipelineStageFlags};
use tracing::error;
use crate::error::CoreError;
use crate::rendering::frame::frame_storage::FrameStorage;
use crate::rendering::{CreateRenderer, FrameArena, RenderContext, RenderFrame, Renderer, Staging};
use crate::scene::SceneView;
use crate::application::stats::StatService;

/// Un nombre de 32 bits par pixel, sans stencil. Tous les GPU de PC le proposent.
const DEPTH_FORMAT: VkFormat = VkFormat::VK_FORMAT_D32_SFLOAT;

#[derive(Debug, Clone, Copy)]
pub struct PresenterDescription {
    /// La taille de la fenêtre.
    pub width: u32,
    pub height: u32,

    pub vsync: bool,

    /// Le nombre de frames préparées en même temps par le CPU, au moins 1.
    pub frames_in_flight: u32,
}

/// Fait passer les images du [`Renderer`] à la fenêtre.
///
/// `Application` s'en sert toute seule. Il ne connaît que la surface de son `Context`, pas la fenêtre : il se teste donc sans elle.
pub struct Presenter {
    renderer: Box<dyn Renderer>,

    frames: Vec<Frame>,
    /// La frame à utiliser au prochain dessin.
    next_frame: usize,

    swap_chain: SwapChain,
    /// Toujours à la taille du swapchain. Une seule suffit : le GPU dessine les frames l'une après l'autre.
    depth: Image,
    /// Le swapchain ne convient plus à la fenêtre : le recréer avant de dessiner.
    needs_recreation: bool,

    /// Voir `Staging`.
    upload_budget: u64,
    stats: StatService,
    context: Context,
}

impl Presenter {
    pub fn new(context: Context, description: &PresenterDescription, create_renderer: CreateRenderer) -> Result<Self, CoreError> {
        let device = context.device();

        let swap_chain_description = SwapChainDescription { width: description.width, height: description.height, vsync: description.vsync, old_swap_chain: None };
        let swap_chain = SwapChain::new(device, context.surface(), &swap_chain_description)?;
        let depth = create_depth_image(device, swap_chain.extent2d())?;

        let command_pool = CommandPool::new(device, &CommandPoolDescription::new(device.graphic_queue().queue_family_index()))?;
        let frames = (0..description.frames_in_flight).map(|_| Frame::new(device, &command_pool)).collect::<Result<Vec<_>, _>>()?;

        let renderer = create_renderer(&RenderContext { device, format: swap_chain.format(), depth_format: DEPTH_FORMAT, frames_in_flight: frames.len() })?;

        Ok(Self {
            renderer,
            frames,
            next_frame: 0,
            swap_chain,
            depth,
            needs_recreation: false,
            upload_budget: Staging::DEFAULT_BUDGET,
            stats: StatService::default(),
            context,
        })
    }

    /// Le service qui recevra les mesures de temps. Sans lui, elles sont perdues.
    pub fn with_stat_service(mut self, stats: StatService) -> Self {
        self.stats = stats;
        self
    }

    /// Ce qu'une frame peut envoyer dans la mémoire du GPU, en octets : voir [`Staging`]. Au moins 64 Kio, et [`Staging::DEFAULT_BUDGET`] par défaut.
    pub fn with_upload_budget(mut self, bytes: u64) -> Self {
        self.upload_budget = bytes.max(Staging::MIN_BUDGET);
        self
    }

    /// Le prochain dessin adaptera le swapchain. Windows envoie beaucoup de changements de taille d'affilée : rien n'est recréé ici.
    pub fn window_resized(&mut self) {
        self.needs_recreation = true;
    }

    /// Attend que le GPU ait fini une frame, pour pouvoir en préparer une nouvelle.
    ///
    /// `draw` le fait aussi. L'appeler avant de lire les entrées évite qu'elles vieillissent pendant l'attente.
    pub fn wait_for_next_frame(&self) -> Result<(), CoreError> {
        self.frames[self.next_frame].finished.wait_for(u64::MAX)?;
        Ok(())
    }

    /// Dessine `view` et présente l'image, à la taille actuelle de la fenêtre. Ne fait rien si la fenêtre est réduite.
    ///
    /// Une erreur est définitive : l'image demandée à la fenêtre n'a pas été rendue. Ne plus appeler `draw` ensuite.
    pub fn draw(&mut self, width: u32, height: u32, view: &SceneView) -> Result<(), CoreError> {
        let device = self.context.device();
        if self.needs_recreation {
            match self.swap_chain.recreate(device, width, height) {
                // `recreate` a attendu le GPU : l'ancienne image de profondeur ne sert plus.
                Ok(()) => {
                    self.depth = create_depth_image(device, self.swap_chain.extent2d())?;
                    self.needs_recreation = false;
                }
                Err(VkError::SwapChainZeroExtent) => return Ok(()),
                Err(error) => return Err(error.into()),
            }
        }

        // 1. Attendre que le GPU ait fini la dernière frame qui utilisait ces objets.
        self.wait_for_next_frame()?;
        let frame = &mut self.frames[self.next_frame];

        // 2. Demander une image. Sans image, il n'y a rien à envoyer au GPU.
        let timer = self.stats.scoped_timer("rendu::attente de l'écran");
        let acquired = self.swap_chain.acquire(&frame.acquired)?;
        drop(timer);
        let Some(image_index) = acquired else {
            self.needs_recreation = true;
            return Ok(());
        };
        let image = self.swap_chain.image(image_index);

        // 3. Laisser le jeu dessiner.
        frame.arena.reset(device)?;
        frame.staging.reset(device)?;
        frame.commands.begin()?;
        self.renderer.render(&RenderFrame {
            view,
            commands: &frame.commands,
            image,
            depth: &self.depth,
            size: self.swap_chain.extent2d(),
            arena: FrameArena { device, storage: &frame.arena },
            staging: Staging { device, storage: &frame.staging, budget: self.upload_budget },
            stats: &self.stats,
            index: self.next_frame,
        })?;
        frame.commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        frame.commands.end()?;

        // 4. Envoyer. Le pilote peut attendre ici, plutôt qu'à l'étape 2.
        let _timer = self.stats.scoped_timer("rendu::envoi et présentation");
        // L'image n'est libre qu'une fois `acquired` signalé : le GPU l'attend avant d'écrire les couleurs. La fence n'est
        // remise à zéro qu'ici : plus tôt, une erreur la laisserait sans personne pour la signaler.
        frame.finished.reset()?;
        let submission = SubmitDescription {
            command_buffers: &[&frame.commands],
            wait_semaphores: &[(&frame.acquired, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)],
            signal_semaphores: &[image.present_semaphore()],
        };
        device.graphic_queue().submit(&submission, Some(&frame.finished))?;

        // 5. Présenter, sans attendre le GPU : la présentation attend elle-même `present_semaphore`.
        if device.present_queue().present(&self.swap_chain, image_index)? == PresentStatus::SwapChainOutdated {
            self.needs_recreation = true;
        }
        self.next_frame = (self.next_frame + 1) % self.frames.len();
        Ok(())
    }
}

fn create_depth_image(device: &Device, size: VkExtent2D) -> Result<Image, VkError> {
    let description = ImageDescription {
        format: DEPTH_FORMAT,
        extent: VkExtent3D::from(size),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT,
        ..Default::default()
    };
    Image::new(device, &description, MemoryAccess::Gpu)
}

impl Drop for Presenter {
    /// Les objets se détruisent tout seuls, ceux du jeu compris, mais le GPU doit avoir fini de s'en servir.
    fn drop(&mut self) {
        if let Err(error) = self.context.device().wait_idle() {
            error!("échec de l'attente du GPU : {error}");
        }
    }
}

/// Ce que le CPU réutilise d'une frame à l'autre, une fois que le GPU a fini.
struct Frame {
    commands: CommandBuffer,
    /// Ce que le GPU lit pendant cette frame seulement.
    arena: FrameStorage,
    /// Ce qu'il copie dans sa mémoire pour les suivantes.
    staging: FrameStorage,
    /// Signalé quand l'image acquise est libre.
    acquired: Semaphore,
    /// Signalée quand le GPU a fini la frame. Déjà signalée à la création : la première attente ne bloque pas.
    finished: Fence,
}

impl Frame {
    fn new(device: &Device, command_pool: &CommandPool) -> Result<Self, VkError> {
        Ok(Self {
            commands: command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?,
            arena: FrameStorage::new(device, "Arène", FrameArena::USAGE)?,
            staging: FrameStorage::new(device, "Staging", Staging::USAGE)?,
            acquired: Semaphore::new(device)?,
            finished: Fence::new(device, &FenceDescription { signaled: true })?,
        })
    }
}
