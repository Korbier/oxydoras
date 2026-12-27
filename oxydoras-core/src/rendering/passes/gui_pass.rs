use std::collections::HashMap;
use std::mem::offset_of;
use bytemuck::NoUninit;
use dear_imgui_rs::render::{DetachedRendererConsumer, DrawCmdSnapshot, DrawDataSnapshot, DrawVert, FrameSnapshot, SnapshotTextureId, TextureBinding, TextureFeedback, TextureOp, TextureRequest, TextureUploadRect};
use dear_imgui_rs::{BackendFlags, ConfigFlags, Context, TextureFormat, TextureId, Ui};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::BufferImageRegion;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::DescriptorResource;
use oxydoras_ext_vulkan::toolkit::image::sampler::{Sampler, SamplerDescription};
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{
    VkBlendFactor, VkCullModeFlags, VkDescriptorPoolSize, VkDescriptorSetLayoutBinding, VkDescriptorType, VkExtent2D, VkExtent3D, VkFormat, VkImageLayout, VkImageUsageFlags, VkIndexType, VkOffset2D, VkPipelineColorBlendAttachmentState,
    VkPushConstantRange, VkSamplerAddressMode, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate,
};
use tracing::warn;
use crate::error::GameError;
use crate::rendering::debug::send_input;
use crate::rendering::graph::{GraphImage, Pass, PassFrame};
use crate::rendering::{RenderContext, RenderFrame};
use crate::scene::SceneView;

/// Dessine l'interface de débogage par-dessus une image, en général la fenêtre. La placer en dernier, après le tone mapping : ses couleurs sont
/// déjà celles de l'écran.
///
/// Les panneaux sont décrits par une fonction du jeu, appelée à chaque frame. Elle ne voit que la [`SceneView`], et demande ses changements par
/// un canal : voir [`debug`](crate::rendering::debug).
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::RenderContext;
/// use oxydoras_core::rendering::graph::RenderGraph;
/// use oxydoras_core::rendering::passes::GuiPass;
///
/// fn add_gui(context: &RenderContext, graph: &mut RenderGraph) -> Result<(), GameError> {
///     // ... après les autres passes
///     let panels = GuiPass::new(context, graph.window(), |ui, view| {
///         ui.window("Scène").build(|| ui.text(format!("{} objets", view.objects.len())));
///     })?;
///     graph.add_pass(panels)?;
///     Ok(())
/// }
/// ```
///
/// Dear ImGui n'accepte qu'un thread à la fois pour tout le programme.
pub struct GuiPass {
    build: Box<BuildGui>,
    /// L'interface de la frame, avec ce que la passe a fait de chaque texture demandée. De `prepare` à `record`.
    drawing: Option<(FrameSnapshot, Vec<TextureFeedback>)>,
    // Détruit avant le contexte, dont il dépend.
    consumer: DetachedRendererConsumer,
    context: Context,

    target: GraphImage,
    textures: HashMap<SnapshotTextureId, GuiTexture>,
    /// Les textures enlevées que le GPU lit peut-être encore, par frame en vol. Voir `GpuMeshes::retired`.
    retired: Vec<Vec<GuiTexture>>,
    /// Les descriptor sets à réutiliser.
    free_sets: Vec<DescriptorSet>,

    pool: DescriptorPool,
    set_layout: DescriptorSetLayout,
    sampler: Sampler,
    layout: PipelineLayout,
    pipeline: Pipeline,
}

/// Décrit les panneaux d'une frame.
type BuildGui = dyn FnMut(&Ui, &SceneView);

/// Une texture que Dear ImGui a demandée. Il agrandit celle des lettres quand il en rencontre de nouvelles.
#[derive(Debug)]
struct GuiTexture {
    width: usize,
    /// Gardés pour les changements : une copie vers le GPU envoie des lignes entières.
    pixels: Vec<[u8; 4]>,
    image: Image,
    set: DescriptorSet,
}

/// Comme `DrawVert`, dans un type que l'arène accepte.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: [u8; 4],
}

/// Même disposition que `Screen`, dans `gui.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Screen {
    scale: [f32; 2],
    translation: [f32; 2],
}

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;

impl GuiPass {
    /// Bien plus que nécessaire : une seule sert aux lettres, et les autres viennent du jeu.
    const MAX_TEXTURES: u32 = 256;

    pub fn new(context: &RenderContext, target: GraphImage, build: impl FnMut(&Ui, &SceneView) + 'static) -> Result<Self, GameError> {
        let mut gui = Context::create();
        // Sinon, Dear ImGui écrirait la place des panneaux dans un fichier `imgui.ini`, là où le jeu est lancé.
        gui.set_ini_filename(None::<String>)?;
        let io = gui.io_mut();
        io.set_config_flags(io.config_flags() | ConfigFlags::DOCKING_ENABLE);
        // Ce que la passe sait faire : créer des textures en cours de route, et dépasser 65 536 sommets par liste.
        io.set_backend_flags(io.backend_flags() | BackendFlags::RENDERER_HAS_TEXTURES | BackendFlags::RENDERER_HAS_VTX_OFFSET);

        let device = context.device;
        let descriptor_type = VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
        let set_layout = DescriptorSetLayout::new(device, &[VkDescriptorSetLayoutBinding::new(0, descriptor_type, FRAGMENT)])?;
        let pool_sizes = [VkDescriptorPoolSize { descriptor_type, descriptor_count: Self::MAX_TEXTURES }];
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription { max_sets: Self::MAX_TEXTURES, pool_sizes: &pool_sizes, update_after_bind: false })?;

        let screen = VkPushConstantRange { stage_flags: VERTEX, offset: 0, size: size_of::<Screen>() as u32 };
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout], push_constant_ranges: &[screen] })?;
        let attribute = |location, format, offset| VkVertexInputAttributeDescription::new(0, location, format, offset as u32);
        let position = VkFormat::VK_FORMAT_R32G32_SFLOAT;
        // L'opacité de l'image reste entière sous un panneau à moitié transparent.
        let blending = VkPipelineColorBlendAttachmentState {
            dst_alpha_blend_factor: VkBlendFactor::VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
            ..VkPipelineColorBlendAttachmentState::with_blending()
        };
        let description = PipelineDescription {
            embedded_shaders: &[(include_bytes!("shaders/gui.vert.spv"), VERTEX), (include_bytes!("shaders/gui.frag.spv"), FRAGMENT)],
            vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
            vertex_input_attribute_description: &[attribute(0, position, offset_of!(Vertex, position)), attribute(1, position, offset_of!(Vertex, uv)), attribute(2, VkFormat::VK_FORMAT_R8G8B8A8_UNORM, offset_of!(Vertex, color))],
            color_blend_attachment_states: &[blending],
            rendering_color_attachment_formats: &[target.format()],
            // Dear ImGui ne garantit pas le sens de ses triangles.
            cull_mode: VkCullModeFlags::VK_CULL_MODE_NONE,
            ..Default::default()
        };
        let address_mode = VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;

        Ok(Self {
            build: Box::new(build),
            drawing: None,
            consumer: gui.create_detached_renderer_consumer()?,
            context: gui,
            target,
            textures: HashMap::new(),
            retired: (0..context.frames_in_flight).map(|_| Vec::new()).collect(),
            free_sets: Vec::new(),
            pool,
            set_layout,
            sampler: Sampler::new(device, &SamplerDescription { address_mode_u: address_mode, address_mode_v: address_mode, ..Default::default() })?,
            pipeline: Pipeline::new(device, &layout, &description)?,
            layout,
        })
    }

    /// Pour changer le style ou la police, ou afficher une image du jeu dans un panneau.
    pub fn context_mut(&mut self) -> &mut Context {
        &mut self.context
    }

    /// Demande ses panneaux au jeu, et en fait des triangles.
    fn build(&mut self, view: &SceneView, size: VkExtent2D) -> Result<FrameSnapshot, GameError> {
        let scale = view.frame.scale_factor;
        let io = self.context.io_mut();
        io.set_display_size([size.width() as f32 / scale, size.height() as f32 / scale]);
        io.set_display_framebuffer_scale([scale; 2]);
        // Dear ImGui refuse une durée nulle.
        io.set_delta_time(view.frame.elapsed.as_secs_f32().max(f32::EPSILON));
        send_input(io, &view.frame);

        let frame = self.context.begin_frame();
        frame.with_ui(|ui| (self.build)(ui, view));
        Ok(frame.render_snapshot(&self.consumer)?)
    }

    /// Fait ce que Dear ImGui demande, et prépare la réponse.
    fn update_texture(&mut self, frame: &RenderFrame, request: &TextureRequest) -> Result<TextureFeedback, GameError> {
        let id = request.texture();
        match request.operation() {
            TextureOp::Create { format, width, height, row_pitch, pixels } => {
                let (width, height) = (*width as usize, *height as usize);
                let mut content = vec![[0; 4]; width * height];
                copy_pixels(&mut content, width, (0, 0), *format, *row_pitch, pixels, (width, height));
                let texture = self.create_texture(frame, width, content)?;
                self.retire(frame, id);
                self.textures.insert(id, texture);
            }
            TextureOp::Update { format, rects, .. } => {
                // Texture inconnue : Dear ImGui la redemandera entière.
                let Some(texture) = self.textures.get_mut(&id) else { return Ok(request.retry()) };
                for TextureUploadRect { rect, row_pitch, data } in rects {
                    let (x, y, width, height) = (rect.x.into(), rect.y.into(), rect.w.into(), rect.h.into());
                    copy_pixels(&mut texture.pixels, texture.width, (x, y), *format, *row_pitch, data, (width, height));
                }
                // Une seule copie, de la première ligne changée à la dernière.
                let first = rects.iter().map(|update| usize::from(update.rect.y)).min().unwrap_or(0);
                let end = rects.iter().map(|update| usize::from(update.rect.y) + usize::from(update.rect.h)).max().unwrap_or(0);
                texture.upload_rows(frame, first, end)?;
            }
            TextureOp::Destroy => {
                self.retire(frame, id);
                return Ok(request.destroyed()?);
            }
        }
        // Dear ImGui veut un numéro, mais ses commandes citent la texture par `id` : le même convient à toutes.
        Ok(request.uploaded(TextureId::new(1))?)
    }

    fn create_texture(&mut self, frame: &RenderFrame, width: usize, pixels: Vec<[u8; 4]>) -> Result<GuiTexture, VkError> {
        let height = pixels.len() / width;
        let description = ImageDescription {
            format: VkFormat::VK_FORMAT_R8G8B8A8_SRGB,
            extent: VkExtent3D::new(width as u32, height as u32, 1),
            usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT,
            ..Default::default()
        };
        let image = Image::new(frame.staging.device, &description, MemoryAccess::Gpu)?;
        let set = match self.free_sets.pop() {
            Some(set) => set,
            None => self.pool.allocate_descriptor_set(&self.set_layout)?,
        };
        let texture = GuiTexture { width, pixels, image, set };
        texture.upload_rows(frame, 0, height)?;
        texture.set.link(0, &DescriptorResource::texture(&texture.image, &self.sampler)?)?;
        Ok(texture)
    }

    fn retire(&mut self, frame: &RenderFrame, id: SnapshotTextureId) {
        self.retired[frame.index].extend(self.textures.remove(&id));
    }
}

impl GuiTexture {
    fn upload_rows(&self, frame: &RenderFrame, first: usize, end: usize) -> Result<(), VkError> {
        if first >= end {
            return Ok(());
        }
        let slice = frame.staging.push(&self.pixels[first * self.width..end * self.width])?;
        let region = BufferImageRegion { buffer_offset: slice.offset, first_row: first as u32, row_count: (end - first) as u32, ..Default::default() };
        frame.commands.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);
        frame.commands.transfer_buffer_to_image_region(slice.buffer, &self.image, &region)?;
        frame.commands.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
        Ok(())
    }
}

/// Copie un rectangle de `size` pixels à la place `(x, y)` d'une image de `width` pixels de large.
fn copy_pixels(image: &mut [[u8; 4]], width: usize, (x, y): (usize, usize), format: TextureFormat, row_pitch: usize, source: &[u8], size: (usize, usize)) {
    if size.0 == 0 {
        return;
    }
    for (row, source) in source.chunks(row_pitch).take(size.1).enumerate() {
        let start = (y + row) * width + x;
        let destination = &mut image[start..start + size.0];
        match format {
            TextureFormat::RGBA32 => destination.copy_from_slice(&source.as_chunks::<4>().0[..size.0]),
            // Seulement l'opacité, pour des lettres : la couleur vient des sommets.
            TextureFormat::Alpha8 => destination.iter_mut().zip(source).for_each(|(pixel, alpha)| *pixel = [255, 255, 255, *alpha]),
        }
    }
}

/// La partie de l'écran où une commande dessine. `None` si elle est vide.
///
/// Un panneau peut dépasser de la fenêtre : Vulkan refuse une place négative.
fn scissor(clip: [f32; 4], data: &DrawDataSnapshot, size: VkExtent2D) -> Option<(VkOffset2D, VkExtent2D)> {
    // Dear ImGui compte en points, et Vulkan en pixels : sur un écran réglé à 150 %, un point fait un pixel et demi.
    let pixel = |value: f32, axis: usize, max: u32| ((value - data.display_pos[axis]) * data.framebuffer_scale[axis]).clamp(0.0, max as f32);
    let (left, top) = (pixel(clip[0], 0, size.width()).floor() as u32, pixel(clip[1], 1, size.height()).floor() as u32);
    let (right, bottom) = (pixel(clip[2], 0, size.width()).ceil() as u32, pixel(clip[3], 1, size.height()).ceil() as u32);
    (left < right && top < bottom).then(|| (VkOffset2D::new(left as i32, top as i32), VkExtent2D::new(right - left, bottom - top)))
}

impl<S> Pass<S> for GuiPass {
    fn name(&self) -> &str {
        "interface"
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.target]
    }

    /// L'interface est construite ici, car elle peut demander des copies de textures, interdites pendant le dessin.
    fn prepare(&mut self, frame: &RenderFrame, _shared: &S) -> Result<(), GameError> {
        let retired = std::mem::take(&mut self.retired[frame.index]);
        self.free_sets.extend(retired.into_iter().map(|texture| texture.set));

        let gui = self.build(frame.view, frame.size)?;
        let feedback = gui.texture_requests().iter().map(|request| self.update_texture(frame, request)).collect::<Result<_, _>>()?;
        self.drawing = Some((gui, feedback));
        Ok(())
    }

    fn record(&mut self, PassFrame { frame, .. }: &PassFrame, _shared: &S) -> Result<(), GameError> {
        let Some((gui, feedback)) = self.drawing.take() else { return Ok(()) };
        let data = gui.draw_data();
        let vertices: Vec<_> = data.draw_lists.iter().flat_map(|list| &list.vtx).map(|&DrawVert { pos, uv, col }| Vertex { position: pos, uv, color: col.to_le_bytes() }).collect();
        let indices: Vec<u16> = data.draw_lists.iter().flat_map(|list| &list.idx).copied().collect();
        if indices.is_empty() {
            return Ok(gui.commit(feedback)?);
        }

        let commands = frame.commands;
        let (vertices, indices) = (frame.arena.push(&vertices)?, frame.arena.push(&indices)?);
        commands.bind_graphic_pipeline(&self.pipeline);
        commands.bind_vertex_buffers(0, &[(vertices.buffer, vertices.offset)]);
        commands.bind_index_buffer(indices.buffer, indices.offset, VkIndexType::VK_INDEX_TYPE_UINT16);
        let scale = data.display_size.map(|size| 2.0 / size);
        let screen = Screen { scale, translation: [-1.0 - data.display_pos[0] * scale[0], -1.0 - data.display_pos[1] * scale[1]] };
        commands.push_constants(&self.layout, VERTEX, 0, &[screen]);

        // Les listes sont à la suite dans les deux buffers.
        let (mut first_vertex, mut first_index) = (0, 0);
        for list in &data.draw_lists {
            for command in &list.commands {
                // Les autres commandes choisissent entre une image lisse et des pixels nets : ici, toujours lisse.
                let DrawCmdSnapshot::Elements { count, clip_rect, texture, vtx_offset, idx_offset } = command else {
                    continue;
                };
                let TextureBinding::Managed(texture) = texture else {
                    warn!("interface : une image donnée par un numéro brut ne s'affiche pas, passer par `GuiPass::context_mut` et `register_texture`");
                    continue;
                };
                let (Some(texture), Some((offset, extent))) = (self.textures.get(texture), scissor(*clip_rect, data, frame.size)) else {
                    continue;
                };
                commands.bind_graphic_descriptor_sets(&self.layout, 0, &[&texture.set], &[]);
                commands.set_scissor_rect(offset, &extent);
                commands.draw_indexed(*count as u32, 1, (first_index + idx_offset) as u32, (first_vertex + vtx_offset) as i32, 0);
            }
            first_vertex += list.vtx.len();
            first_index += list.idx.len();
        }
        // Les textures demandées sont prêtes. Sans cette réponse, Dear ImGui les redemanderait.
        Ok(gui.commit(feedback)?)
    }
}
