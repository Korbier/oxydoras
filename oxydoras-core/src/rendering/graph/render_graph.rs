use std::fmt::{Debug, Formatter};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::image::Image;
use oxydoras_ext_vulkan::toolkit::vk::{VkAttachmentLoadOp, VkFormat, VkImageLayout, VkRenderingAttachmentInfo};
use crate::error::{CoreError, GameError};
use crate::rendering::graph::gpu_timers::GpuTimers;
use crate::rendering::graph::images::Images;
use crate::rendering::graph::{GraphImage, Pass, PassFrame};
use crate::rendering::passes::FullScreenPass;
use crate::rendering::{RenderContext, RenderFrame};

/// Les passes d'un [`Renderer`](crate::rendering::Renderer), dans l'ordre où elles s'exécutent, et les images qu'elles se transmettent.
///
/// Se construit une fois, au démarrage, puis s'exécute à chaque frame :
///
/// ```no_run
/// use std::path::Path;
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::graph::{Pass, RenderGraph};
/// use oxydoras_core::rendering::passes::FullScreenPass;
/// use oxydoras_core::rendering::{RenderContext, RenderFrame, Renderer};
/// use oxydoras_ext_vulkan::toolkit::vk::VkFormat;
/// # use oxydoras_core::rendering::graph::{GraphImage, PassFrame};
/// # struct ScenePass(GraphImage);
/// # impl ScenePass { fn new(_: &RenderContext, color: GraphImage) -> Result<Self, GameError> { Ok(Self(color)) } }
/// # impl Pass for ScenePass {
/// #     fn name(&self) -> &str { "scène" }
/// #     fn writes(&self) -> Vec<GraphImage> { vec![self.0] }
/// #     fn record(&mut self, _: &PassFrame, _: &()) -> Result<(), GameError> { Ok(()) }
/// # }
///
/// struct GameRenderer {
///     graph: RenderGraph,
/// }
///
/// impl GameRenderer {
///     fn new(context: &RenderContext) -> Result<Self, GameError> {
///         let mut graph = RenderGraph::new(context);
///         let window = graph.window();
///         let color = graph.create_image("scène", VkFormat::VK_FORMAT_R8G8B8A8_SRGB);
///         graph.add_pass(ScenePass::new(context, color)?)?;
///         graph.add_pass(FullScreenPass::new(context, "sépia", Path::new("shaders/sepia.frag.spv"), color, window)?)?;
///         Ok(Self { graph })
///     }
/// }
///
/// impl Renderer for GameRenderer {
///     fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
///         self.graph.execute(frame, &())
///     }
/// }
/// ```
///
/// `S` est ce que les passes se partagent : voir [`Pass`].
pub struct RenderGraph<S = ()> {
    images: Images,
    passes: Vec<PlannedPass<S>>,
    /// Les images qu'une passe écrit déjà.
    written: Vec<GraphImage>,
    gpu_timers: GpuTimers,
    frames_in_flight: usize,
}

/// Une passe, et ce qu'elle a déclaré quand elle a été ajoutée.
struct PlannedPass<S> {
    pass: Box<dyn Pass<S>>,
    /// Le nom de sa mesure de temps sur le CPU.
    timer: String,
    reads: Vec<GraphImage>,
    colors: Vec<Write>,
    depth: Option<Write>,
    /// Ce qui la remplace quand elle est coupée. Créé la première fois.
    copy: Option<FullScreenPass>,
}

#[derive(Debug, Clone, Copy)]
struct Write {
    image: GraphImage,
    /// La première passe qui écrit une image l'efface. Les suivantes dessinent par-dessus.
    is_first: bool,
}

impl<S> RenderGraph<S> {
    pub fn new(context: &RenderContext) -> Self {
        Self {
            images: Images::new(context),
            passes: Vec::new(),
            written: Vec::new(),
            gpu_timers: GpuTimers::new(context),
            frames_in_flight: context.frames_in_flight,
        }
    }

    /// Un graphe qui dessine par-dessus une fenêtre déjà dessinée pendant la même frame : sa première passe ne l'efface pas.
    pub(in crate::rendering) fn over_window(context: &RenderContext) -> Self {
        let mut graph = Self::new(context);
        graph.written.push(graph.window());
        graph
    }

    /// L'image de la fenêtre. Au moins une passe doit l'écrire.
    pub fn window(&self) -> GraphImage {
        self.images.window()
    }

    /// La profondeur fournie par le moteur, [`RenderFrame::depth`]. Elle ne se lit pas dans un shader : pour cela, créer la sienne avec
    /// [`create_image`](Self::create_image) et le format [`RenderContext::depth_format`].
    pub fn depth(&self) -> GraphImage {
        self.images.depth()
    }

    /// Une image à la taille de la fenêtre, qu'une passe écrit et qu'une autre lit. Avec un format de profondeur, elle sert au test de
    /// profondeur.
    ///
    /// Son contenu ne dure qu'une frame : la première passe qui l'écrit l'efface.
    pub fn create_image(&mut self, name: &'static str, format: VkFormat) -> GraphImage {
        self.images.add(name, format, 1)
    }

    /// Comme [`create_image`](Self::create_image), mais `divisor` fois moins large et moins haute que la fenêtre : avec 2, quatre fois moins de pixels
    /// à calculer. Pour ce qui est flou de toute façon, comme un halo de lumière.
    ///
    /// Le graphe règle le viewport à sa taille. [`RenderFrame::size`] reste celle de la fenêtre.
    pub fn create_reduced_image(&mut self, name: &'static str, format: VkFormat, divisor: u32) -> GraphImage {
        self.images.add(name, format, divisor)
    }

    /// La couleur d'une image avant que la première passe y dessine. Noir par défaut. Sans effet sur une profondeur.
    pub fn set_background(&mut self, image: GraphImage, color: [f32; 4]) {
        self.images.set_background(image, color);
    }

    /// Ajoute une passe après les autres.
    ///
    /// Renvoie `CoreError::RenderGraphInvalid` si elle lit une image qu'aucune passe précédente n'écrit, ou si ses images ne vont pas ensemble.
    pub fn add_pass(&mut self, pass: impl Pass<S> + 'static) -> Result<(), CoreError> {
        let (reads, writes) = (pass.reads(), pass.writes());
        let refuse = |reason: String| Err(CoreError::RenderGraphInvalid { reason: format!("passe « {} » : {reason}", pass.name()) });

        if writes.is_empty() {
            return refuse("elle n'écrit aucune image".to_string());
        }
        for image in &reads {
            let name = self.images.name(*image);
            if !self.images.can_be_read(*image) {
                return refuse(format!("l'image « {name} » du moteur ne peut pas être lue, il faut dessiner dans une image créée par `create_image`"));
            }
            if writes.contains(image) {
                return refuse(format!("elle lit et écrit l'image « {name} » à la fois"));
            }
            if !self.written.contains(image) {
                return refuse(format!("elle lit l'image « {name} », qu'aucune passe précédente n'écrit"));
            }
        }
        if (1..writes.len()).any(|index| writes[..index].contains(&writes[index])) {
            return refuse("elle écrit deux fois la même image".to_string());
        }
        if writes.iter().filter(|image| image.is_depth()).count() > 1 {
            return refuse("elle écrit plusieurs profondeurs".to_string());
        }
        if writes.iter().any(|image| !image.has_same_size(writes[0])) {
            return refuse("elle écrit des images de tailles différentes".to_string());
        }

        let writes = writes.iter().map(|&image| Write { image, is_first: !self.written.contains(&image) });
        let (depth, colors): (Vec<_>, Vec<_>) = writes.partition(|write| write.image.is_depth());
        self.written.extend(colors.iter().chain(&depth).filter(|write| write.is_first).map(|write| write.image));
        self.passes.push(PlannedPass {
            timer: format!("rendu::{}", pass.name()),
            pass: Box::new(pass),
            reads,
            colors,
            depth: depth.first().copied(),
            copy: None,
        });
        Ok(())
    }

    /// Les noms des passes ajoutées jusqu'ici, dans l'ordre et sans doublon. À donner à [`passes_window`](crate::rendering::debug::passes_window).
    ///
    /// Demandés avant d'ajouter l'interface, ils ne la contiennent pas : elle ne pourra pas se couper elle-même.
    pub fn pass_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for planned in &self.passes {
            let name = planned.pass.name();
            if !names.iter().any(|other| other == name) {
                names.push(name.to_string());
            }
        }
        names
    }

    /// Enregistre toutes les passes, dans l'ordre, et mesure le temps de chacune : voir [`stats`](crate::application::stats). Sur le GPU, une mesure ne compte pas
    /// les copies demandées dans [`Pass::prepare`].
    ///
    /// Une passe citée dans [`SceneView::disabled_passes`](crate::scene::SceneView::disabled_passes) est coupée, et les suivantes marchent toujours :
    /// - si elle transforme une image en une autre, comme un effet, la première couleur qu'elle lit est recopiée telle quelle ;
    /// - sinon, elle ne dessine rien. Si elle était la première à écrire une image, il n'y reste que la couleur de fond.
    ///
    /// Avant, mettre à jour ce que `shared` contient, comme [`GpuMeshes`](crate::rendering::GpuMeshes) : les passes ne peuvent que le lire.
    pub fn execute(&mut self, frame: &RenderFrame, shared: &S) -> Result<(), GameError> {
        if !self.written.contains(&self.window()) {
            return Err(CoreError::RenderGraphInvalid { reason: "aucune passe n'écrit dans la fenêtre".to_string() }.into());
        }
        self.images.prepare(frame)?;
        let is_enabled = |planned: &PlannedPass<S>| !frame.view.disabled_passes.contains(planned.pass.name());
        for planned in self.passes.iter_mut().filter(|planned| is_enabled(planned)) {
            let _timer = frame.stats.scoped_timer(&planned.timer);
            planned.pass.prepare(frame, shared)?;
        }

        // Une passe ajoutée depuis n'a pas encore de mesure.
        let gpu_times = self.gpu_timers.start(frame, self.passes.len())?;
        for (planned, time) in self.passes.iter().zip(gpu_times) {
            frame.stats.record_gpu(planned.pass.name(), time);
        }
        let context = RenderContext {
            device: frame.staging.device,
            format: self.images.window().format(),
            depth_format: self.images.depth().format(),
            frames_in_flight: self.frames_in_flight,
        };
        for planned in &mut self.passes {
            let _timer = frame.stats.scoped_timer(&planned.timer);
            let is_enabled = is_enabled(planned);
            if !is_enabled {
                planned.prepare_copy(&context)?;
            }
            // Même coupée : une image effacée ici doit l'être quand même.
            planned.begin(frame, &self.images)?;
            let pass_frame = PassFrame { frame, images: &self.images, reads: &planned.reads };
            if is_enabled {
                planned.pass.record(&pass_frame, shared)?;
            } else if let Some(copy) = &mut planned.copy {
                copy.record(&pass_frame, shared)?;
            }
            frame.commands.end_rendering();
            self.gpu_timers.end_pass(frame)?;
        }
        Ok(())
    }

    /// Une image créée par ce graphe, telle que la dernière frame l'a laissée. `None` avant la première frame, et pour les images du moteur.
    ///
    /// Une passe n'en a pas besoin : elle a [`PassFrame::image`].
    pub fn image(&self, id: GraphImage) -> Option<&Image> {
        self.images.get(id)
    }
}

impl<S> PlannedPass<S> {
    /// Crée la copie qui remplace la passe, si elle transforme une image en une autre.
    fn prepare_copy(&mut self, context: &RenderContext) -> Result<(), VkError> {
        // Une passe qui dessine par-dessus une autre n'a rien à recopier : ce qui est dessous reste.
        let source = self.reads.iter().find(|image| !image.is_depth());
        if let (None, Some(&source), &[Write { image: target, is_first: true }], None) = (&self.copy, source, &self.colors[..], self.depth) {
            self.copy = Some(FullScreenPass::copy(context, source, target)?);
        }
        Ok(())
    }

    /// Attend les passes précédentes, puis commence à dessiner.
    fn begin(&self, frame: &RenderFrame, images: &Images) -> Result<(), VkError> {
        let commands = frame.commands;
        for image in &self.reads {
            commands.transition_image_layout(images.resolve(frame, *image)?.0, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
        }

        // `transition_image_layout` pose une barrière même si la disposition ne change pas : deux passes qui écrivent la même image s'attendent.
        let attach = |write: &Write| {
            let (image, view) = images.resolve(frame, write.image)?;
            let (layout, attachment) = if write.image.is_depth() {
                (VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL, VkRenderingAttachmentInfo::depth(view))
            } else {
                (VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VkRenderingAttachmentInfo::color(view, images.background(write.image)))
            };
            commands.transition_image_layout(image, layout);
            Ok(if write.is_first { attachment } else { attachment.load_op(VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_LOAD) })
        };
        let colors = self.colors.iter().map(attach).collect::<Result<Vec<_>, VkError>>()?;
        let depth = self.depth.as_ref().map(attach).transpose()?;

        // Toutes les images écrites ont la même taille, et il y en a au moins une : `add_pass` l'a vérifié.
        let first = self.colors.first().or(self.depth.as_ref()).expect("au moins une image écrite");
        let size = first.image.size_in(frame.size);
        commands.begin_rendering(&size, depth, &colors);
        commands.set_viewport_and_scissor(&size);
        Ok(())
    }
}

impl<S> Debug for RenderGraph<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RenderGraph").field("passes", &self.passes.iter().map(|planned| planned.pass.name()).collect::<Vec<_>>()).field("images", &self.images).finish()
    }
}
