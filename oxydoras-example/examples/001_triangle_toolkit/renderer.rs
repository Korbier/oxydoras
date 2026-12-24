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
const FRAMES_IN_FLIGHT: usize = 2;

/// Même disposition que les entrées de `shaders/triangle.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 2],
    color: [f32; 3],
}

const BACKGROUND: [f32; 4] = [0.02, 0.02, 0.05, 1.0];

// Dans Vulkan, y vaut -1 en haut et 1 en bas. Les sommets tournent dans le sens inverse des aiguilles d'une montre : c'est la face
// avant, et `Pipeline` ne dessine pas l'autre.
const VERTICES: [Vertex; 3] = [Vertex { position: [0.0, -0.5], color: [1.0, 0.0, 0.0] }, Vertex { position: [-0.5, 0.5], color: [0.0, 1.0, 0.0] }, Vertex { position: [0.5, 0.5], color: [0.0, 0.0, 1.0] }];
const INDICES: [u16; 3] = [0, 1, 2];

/// Lus au démarrage du programme, dans le dossier de l'exemple.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/001_triangle_toolkit/shaders/triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/001_triangle_toolkit/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Tout ce qu'il faut pour dessiner. Chaque objet garde en vie ceux dont il dépend : l'ordre des champs est libre.
pub struct Renderer {
    frames: [Frame; FRAMES_IN_FLIGHT],
    /// La frame à utiliser au prochain dessin.
    next_frame: usize,

    vertices: Buffer,
    indices: Buffer,
    pipeline: Pipeline,

    swap_chain: SwapChain,
    /// Le swapchain ne convient plus à la fenêtre : le recréer avant de dessiner.
    needs_recreation: bool,

    context: Context,
}

impl Renderer {
    /// La fenêtre doit rester ouverte tant que le rendu existe.
    pub fn new(window: &Window) -> Result<Self, Box<dyn Error>> {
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
        let context = Context::new(&vulkan, &description, |instance| create_surface(instance, window))?;
        let device = context.device();

        // 2. Les images de la fenêtre.
        let size = window.inner_size();
        let description = SwapChainDescription {
            width: size.width,
            height: size.height,
            vsync: true,
            frame_count: FRAMES_IN_FLIGHT as u32,
            old_swap_chain: None,
        };
        let swap_chain = SwapChain::new(device, context.surface(), &description)?;

        // 3. Ce qu'on dessine, et comment.
        let vertices = create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &VERTICES)?;
        let indices = create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &INDICES)?;
        let pipeline = create_pipeline(device, swap_chain.format())?;

        // 4. De quoi enregistrer et suivre chaque frame.
        let command_pool = CommandPool::new(device, &CommandPoolDescription::new(device.graphic_queue().queue_family_index()))?;
        let frames = [Frame::new(device, &command_pool)?, Frame::new(device, &command_pool)?];

        Ok(Self { frames, next_frame: 0, vertices, indices, pipeline, swap_chain, needs_recreation: false, context })
    }

    /// Le prochain dessin adaptera le swapchain. Windows envoie beaucoup de changements de taille d'affilée : rien n'est recréé ici.
    pub fn window_resized(&mut self) {
        self.needs_recreation = true;
    }

    /// Dessine et présente une image, à la taille actuelle de la fenêtre.
    pub fn draw(&mut self, width: u32, height: u32) -> Result<(), VkError> {
        let device = self.context.device();
        if self.needs_recreation {
            match self.swap_chain.recreate(device, width, height) {
                Ok(()) => self.needs_recreation = false,
                // La fenêtre vient d'être réduite : rien à dessiner pour l'instant.
                Err(VkError::SwapChainZeroExtent) => return Ok(()),
                Err(error) => return Err(error),
            }
        }

        // 1. Attendre que le GPU ait fini la dernière frame qui utilisait ces objets.
        let frame = &self.frames[self.next_frame];
        frame.finished.wait_for(u64::MAX)?;

        // 2. Demander une image. Sans image, rien ne sera envoyé au GPU : ne pas toucher à la fence, que personne ne signalerait plus.
        let Some(index) = self.swap_chain.acquire(&frame.acquired)? else {
            self.needs_recreation = true;
            return Ok(());
        };
        frame.finished.reset()?;

        // 3. Dessiner. L'image n'est libre qu'une fois `acquired` signalé : le GPU l'attend avant d'écrire les couleurs.
        self.record(&frame.commands, index)?;
        let submission = SubmitDescription {
            command_buffers: &[&frame.commands],
            wait_semaphores: &[(&frame.acquired, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)],
            signal_semaphores: &[self.swap_chain.image(index).present_semaphore()],
        };
        device.graphic_queue().submit(&submission, Some(&frame.finished))?;

        // 4. Présenter, sans attendre le GPU : la présentation attend elle-même `present_semaphore`.
        if device.present_queue().present(&self.swap_chain, index)? == PresentStatus::SwapChainOutdated {
            self.needs_recreation = true;
        }
        self.next_frame = (self.next_frame + 1) % FRAMES_IN_FLIGHT;
        Ok(())
    }

    fn record(&self, commands: &CommandBuffer, index: usize) -> Result<(), VkError> {
        let image = self.swap_chain.image(index);
        let size = self.swap_chain.extent2d();

        commands.begin()?;
        commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);

        commands.begin_rendering(&size, None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), BACKGROUND)]);
        commands.bind_graphic_pipeline(&self.pipeline);
        commands.set_viewport_and_scissor(&size);
        commands.bind_vertex_buffers(0, &[(&self.vertices, 0)]);
        commands.bind_index_buffer(&self.indices, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        commands.draw_indexed(INDICES.len() as u32, 1, 0, 0, 0);
        commands.end_rendering();

        commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        commands.end()
    }
}

impl Drop for Renderer {
    /// Les objets se détruisent tout seuls, mais le GPU doit avoir fini de s'en servir.
    fn drop(&mut self) {
        if let Err(error) = self.context.device().raw().wait_idle() {
            eprintln!("échec de l'attente du GPU : {error}");
        }
    }
}

/// Ce que le CPU réutilise d'une frame à l'autre, une fois que le GPU a fini.
struct Frame {
    commands: CommandBuffer,
    /// Signalé quand l'image acquise est libre.
    acquired: RawSemaphore,
    /// Signalée quand le GPU a fini la frame. Déjà signalée à la création : la première attente ne bloque pas.
    finished: RawFence,
}

impl Frame {
    fn new(device: &Device, command_pool: &CommandPool) -> Result<Self, VkError> {
        Ok(Self {
            commands: command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?,
            acquired: RawSemaphore::new(device.raw())?,
            finished: RawFence::new(device.raw(), &RawFenceDescription { signaled: true })?,
        })
    }
}

/// La surface relie Vulkan à la fenêtre Windows.
fn create_surface(instance: &Arc<RawInstance>, window: &Window) -> Result<RawSurface, VkError> {
    let Ok(RawWindowHandle::Win32(win32)) = window.window_handle().map(|handle| handle.as_raw()) else {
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
fn create_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, content: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &RawBufferDescription::new(size_of_val(content) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    buffer.write(content)?;
    Ok(buffer)
}

/// Le pipeline réunit les shaders et les réglages du dessin. `format` est celui des images du swapchain.
fn create_pipeline(device: &Device, format: VkFormat) -> Result<Pipeline, VkError> {
    // Ces shaders ne lisent ni buffer, ni texture, ni push constant.
    let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;

    let description = PipelineDescription {
        shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
        // Comment lire un `Vertex` dans le vertex buffer.
        vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
        vertex_input_attribute_description: &[
            VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, offset_of!(Vertex, position) as u32),
            VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset_of!(Vertex, color) as u32),
        ],
        rendering_color_attachment_formats: &[format],
        ..Default::default()
    };
    Pipeline::new(device, &layout, &description)
}
