use std::error::Error;
use std::ffi::c_void;
use std::mem::offset_of;
use std::path::Path;
use std::sync::Arc;

use oxydoras_vulkan::binding::constants::extensions::extension::KHR_WIN32_SURFACE_NAME;
use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkFormat, VkImageLayout, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkPipelineStageFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::queue::{PresentStatus, SubmitDescription};
use oxydoras_vulkan::toolkit::context::{Context, ContextDescription};
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawDebuggerDescription, RawFence, RawFenceDescription, RawInstance, RawSemaphore, RawSurface};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

/// Le CPU prépare une frame pendant que le GPU dessine la précédente.
const FRAMES_EN_VOL: usize = 2;

/// Même disposition que les entrées de `shaders/triangle.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Sommet {
    position: [f32; 2],
    couleur: [f32; 3],
}

const FOND: [f32; 4] = [0.02, 0.02, 0.05, 1.0];

// Dans Vulkan, y vaut -1 en haut et 1 en bas. Les sommets tournent dans le sens inverse des aiguilles d'une montre : c'est la face
// avant, et `Pipeline` ne dessine pas l'autre.
const SOMMETS: [Sommet; 3] = [Sommet { position: [0.0, -0.5], couleur: [1.0, 0.0, 0.0] }, Sommet { position: [-0.5, 0.5], couleur: [0.0, 1.0, 0.0] }, Sommet { position: [0.5, 0.5], couleur: [0.0, 0.0, 1.0] }];
const INDICES: [u16; 3] = [0, 1, 2];

/// Lus au démarrage du programme, dans le dossier de l'exemple.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/001_triangle_toolkit/shaders/triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/001_triangle_toolkit/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Tout ce qu'il faut pour dessiner. Chaque objet garde en vie ceux dont il dépend : l'ordre des champs est libre.
pub struct Rendu {
    frames: [Frame; FRAMES_EN_VOL],
    /// La frame à utiliser au prochain dessin.
    prochaine: usize,

    sommets: Buffer,
    indices: Buffer,
    pipeline: Pipeline,

    swap_chain: SwapChain,
    /// Le swapchain ne convient plus à la fenêtre : le recréer avant de dessiner.
    a_recreer: bool,

    contexte: Context,
}

impl Rendu {
    /// La fenêtre doit rester ouverte tant que le rendu existe.
    pub fn new(fenetre: &Window) -> Result<Self, Box<dyn Error>> {
        // 1. L'instance, la surface et le device.
        let vulkan = VkVulkan::new(VkLibrary::system()?)?;
        let description = ContextDescription {
            application_name: c"001_triangle_toolkit",
            application_version: 1,
            surface_extensions: &[VkName::new(KHR_WIN32_SURFACE_NAME)],
            device: DeviceDescription::default(),
            // Les validation layers viennent du SDK Vulkan : avec `--release`, l'exemple s'en passe.
            debugger: cfg!(debug_assertions).then(RawDebuggerDescription::default),
        };
        let contexte = Context::new(&vulkan, &description, |instance| creer_surface(instance, fenetre))?;
        let device = contexte.device();

        // 2. Les images de la fenêtre.
        let taille = fenetre.inner_size();
        let description = SwapChainDescription {
            width: taille.width,
            height: taille.height,
            vsync: true,
            frame_count: FRAMES_EN_VOL as u32,
            old_swap_chain: None,
        };
        let swap_chain = SwapChain::new(device, contexte.surface(), &description)?;

        // 3. Ce qu'on dessine, et comment.
        let sommets = creer_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &SOMMETS)?;
        let indices = creer_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &INDICES)?;
        let pipeline = creer_pipeline(device, swap_chain.format())?;

        // 4. De quoi enregistrer et suivre chaque frame.
        let command_pool = CommandPool::new(device, &CommandPoolDescription::new(device.graphic_queue().queue_family_index()))?;
        let frames = [Frame::new(device, &command_pool)?, Frame::new(device, &command_pool)?];

        Ok(Self { frames, prochaine: 0, sommets, indices, pipeline, swap_chain, a_recreer: false, contexte })
    }

    /// Le prochain dessin adaptera le swapchain. Windows envoie beaucoup de changements de taille d'affilée : rien n'est recréé ici.
    pub fn fenetre_redimensionnee(&mut self) {
        self.a_recreer = true;
    }

    /// Dessine et présente une image, à la taille actuelle de la fenêtre.
    pub fn dessiner(&mut self, largeur: u32, hauteur: u32) -> Result<(), VkError> {
        let device = self.contexte.device();
        if self.a_recreer {
            match self.swap_chain.recreate(device, largeur, hauteur) {
                Ok(()) => self.a_recreer = false,
                // La fenêtre vient d'être réduite : rien à dessiner pour l'instant.
                Err(VkError::SwapChainZeroExtent) => return Ok(()),
                Err(erreur) => return Err(erreur),
            }
        }

        // 1. Attendre que le GPU ait fini la dernière frame qui utilisait ces objets.
        let frame = &self.frames[self.prochaine];
        frame.terminee.wait_for(u64::MAX)?;

        // 2. Demander une image. Sans image, rien ne sera envoyé au GPU : ne pas toucher à la fence, que personne ne signalerait plus.
        let Some(index) = self.swap_chain.acquire(&frame.acquise)? else {
            self.a_recreer = true;
            return Ok(());
        };
        frame.terminee.reset()?;

        // 3. Dessiner. L'image n'est libre qu'une fois `acquise` signalé : le GPU l'attend avant d'écrire les couleurs.
        self.enregistrer(&frame.commandes, index)?;
        let envoi = SubmitDescription {
            command_buffers: &[&frame.commandes],
            wait_semaphores: &[(&frame.acquise, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)],
            signal_semaphores: &[self.swap_chain.image(index).present_semaphore()],
        };
        device.graphic_queue().submit(&envoi, Some(&frame.terminee))?;

        // 4. Présenter, sans attendre le GPU : la présentation attend elle-même `present_semaphore`.
        if device.present_queue().present(&self.swap_chain, index)? == PresentStatus::SwapChainOutdated {
            self.a_recreer = true;
        }
        self.prochaine = (self.prochaine + 1) % FRAMES_EN_VOL;
        Ok(())
    }

    fn enregistrer(&self, commandes: &CommandBuffer, index: usize) -> Result<(), VkError> {
        let image = self.swap_chain.image(index);
        let taille = self.swap_chain.extent2d();

        commandes.begin()?;
        commandes.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);

        commandes.begin_rendering(&taille, None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), FOND)]);
        commandes.bind_graphic_pipeline(&self.pipeline);
        commandes.set_viewport_and_scissor(&taille);
        commandes.bind_vertex_buffers(0, &[(&self.sommets, 0)]);
        commandes.bind_index_buffer(&self.indices, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        commandes.draw_indexed(INDICES.len() as u32, 1, 0, 0, 0);
        commandes.end_rendering();

        commandes.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        commandes.end()
    }
}

impl Drop for Rendu {
    /// Les objets se détruisent tout seuls, mais le GPU doit avoir fini de s'en servir.
    fn drop(&mut self) {
        if let Err(erreur) = self.contexte.device().raw().wait_idle() {
            eprintln!("échec de l'attente du GPU : {erreur}");
        }
    }
}

/// Ce que le CPU réutilise d'une frame à l'autre, une fois que le GPU a fini.
struct Frame {
    commandes: CommandBuffer,
    /// Signalé quand l'image acquise est libre.
    acquise: RawSemaphore,
    /// Signalée quand le GPU a fini la frame. Déjà signalée à la création : la première attente ne bloque pas.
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
}

/// La surface relie Vulkan à la fenêtre Windows.
fn creer_surface(instance: &Arc<RawInstance>, fenetre: &Window) -> Result<RawSurface, VkError> {
    let Ok(RawWindowHandle::Win32(win32)) = fenetre.window_handle().map(|handle| handle.as_raw()) else {
        panic!("la fenêtre n'est pas une fenêtre Win32 ouverte");
    };
    let hinstance = win32.hinstance.expect("winit donne toujours hinstance").get() as *mut c_void;
    let hwnd = win32.hwnd.get() as *mut c_void;

    let mut surface = VkNonDispatchableHandle::null();
    // SAFETY: l'instance et la fenêtre sont valides, et la surface n'appartient qu'au `RawSurface` renvoyé.
    unsafe {
        instance.vulkan().khr_win32_surface()?.vk_create_win32_surface_khr(&instance.handle(), hinstance, hwnd, &mut surface).into_result()?;
        RawSurface::from_handle(instance, surface)
    }
}

/// Un buffer que le CPU remplit directement. Pour de gros objets, mieux vaut une mémoire réservée au GPU et une copie.
fn creer_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, contenu: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &RawBufferDescription::new(size_of_val(contenu) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    buffer.write(contenu)?;
    Ok(buffer)
}

/// Le pipeline réunit les shaders et les réglages du dessin. `format` est celui des images du swapchain.
fn creer_pipeline(device: &Device, format: VkFormat) -> Result<Pipeline, VkError> {
    // Ces shaders ne lisent ni buffer, ni texture, ni push constant.
    let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;

    let description = PipelineDescription {
        shaders: &SHADERS.map(|(chemin, etape)| (Path::new(chemin), etape)),
        // Comment lire un `Sommet` dans le vertex buffer.
        vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Sommet>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
        vertex_input_attribute_description: &[
            VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, offset_of!(Sommet, position) as u32),
            VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset_of!(Sommet, couleur) as u32),
        ],
        rendering_color_attachment_formats: &[format],
        ..Default::default()
    };
    Pipeline::new(device, &layout, &description)
}
