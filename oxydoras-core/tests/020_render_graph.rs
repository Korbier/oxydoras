//! Exemple : dessiner en plusieurs passes, où l'une relit l'image d'une autre.
//!
//! Chaque passe dit ce qu'elle lit et ce qu'elle écrit. Le graphe crée les images, les efface avant la première écriture, et pose les barrières.
//! Un graphe impossible est refusé dès sa construction.

mod common;
#[path = "common/image_copy.rs"]
mod image_copy;
#[path = "common/picture.rs"]
mod picture;

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use common::{assert_no_validation_message, create_context};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;
use oxydoras_core::rendering::{Presenter, PresenterDescription, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::SceneView;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkFormat, VkPushConstantRange, VkShaderStageFlags};
use image_copy::ImageCopy;
use picture::{FORMAT, Picture, draw_picture};

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;

const PAINT_SHADERS: [(&str, VkShaderStageFlags); 2] = [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/paint.vert.spv"), VERTEX), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/paint.frag.spv"), FRAGMENT)];
const SWAP_COLORS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/swap_colors.frag.spv");

/// Une passe qui ne dessine rien, pour vérifier ce que le graphe accepte.
struct EmptyPass {
    reads: Vec<GraphImage>,
    writes: Vec<GraphImage>,
}

impl<S> Pass<S> for EmptyPass {
    fn name(&self) -> &str {
        "vide"
    }

    fn reads(&self) -> Vec<GraphImage> {
        self.reads.clone()
    }

    fn writes(&self) -> Vec<GraphImage> {
        self.writes.clone()
    }

    fn record(&mut self, _frame: &PassFrame, _shared: &S) -> Result<(), GameError> {
        Ok(())
    }
}

fn empty(reads: &[GraphImage], writes: &[GraphImage]) -> EmptyPass {
    EmptyPass { reads: reads.to_vec(), writes: writes.to_vec() }
}

/// Une passe qui dessine un rectangle, à partir du coin en haut à gauche.
struct PaintPass {
    images: Vec<GraphImage>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    paint: Paint,
}

/// Comme dans `paint.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Paint {
    color: [f32; 4],
    /// De 0 à 1.
    size: [f32; 2],
    /// 1 tout près, 0 au plus loin.
    depth: f32,
}

impl PaintPass {
    fn new(context: &RenderContext, color: GraphImage, depth: GraphImage, paint: Paint) -> Result<Self, GameError> {
        let range = VkPushConstantRange { stage_flags: VERTEX | FRAGMENT, offset: 0, size: size_of::<Paint>() as u32 };
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[range] })?;
        let description = PipelineDescription {
            shaders: &PAINT_SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            rendering_color_attachment_formats: &[color.format()],
            rendering_depth_attachment_format: depth.format(),
            ..Default::default()
        };
        Ok(Self { images: vec![color, depth], pipeline: Pipeline::new(context.device, &layout, &description)?, layout, paint })
    }
}

/// Ce que les passes d'un test se partagent : le nombre de rectangles dessinés.
type Count = Cell<u32>;

impl Pass<Count> for PaintPass {
    fn name(&self) -> &str {
        "rectangle"
    }

    fn writes(&self) -> Vec<GraphImage> {
        self.images.clone()
    }

    fn record(&mut self, PassFrame { frame, .. }: &PassFrame, count: &Count) -> Result<(), GameError> {
        frame.commands.bind_graphic_pipeline(&self.pipeline);
        frame.commands.push_constants(&self.layout, VERTEX | FRAGMENT, 0, &[self.paint]);
        frame.commands.draw(6, 1, 0, 0);
        count.set(count.get() + 1);
        Ok(())
    }
}

/// Dessine le résultat du graphe une seconde fois, dans l'image que le test relit.
struct GraphRenderer {
    graph: RenderGraph<Count>,
    result: GraphImage,
    count: Count,
    copy: ImageCopy,
}

impl GraphRenderer {
    /// `effect` crée la passe qui lit la scène et écrit le résultat.
    fn new(context: &RenderContext, picture: Picture, effect: impl FnOnce(&RenderContext, GraphImage, GraphImage) -> Result<FullScreenPass, VkError>) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let (window, depth) = (graph.window(), graph.depth());
        let scene = graph.create_image("scène", VkFormat::VK_FORMAT_R16G16B16A16_SFLOAT);
        let result = graph.create_image("résultat", FORMAT);
        graph.set_background(scene, [1.0, 0.0, 0.0, 1.0]);

        // La seconde passe garde les couleurs et la profondeur de la première : son rectangle est plus grand, mais derrière.
        graph.add_pass(PaintPass::new(context, scene, depth, Paint { color: [0.0, 1.0, 0.0, 1.0], size: [0.25, 0.5], depth: 0.8 })?)?;
        graph.add_pass(PaintPass::new(context, scene, depth, Paint { color: [0.0, 0.0, 1.0, 1.0], size: [0.75, 1.0], depth: 0.3 })?)?;
        graph.add_pass(effect(context, scene, result)?)?;
        graph.add_pass(FullScreenPass::new(context, "affichage", Path::new(SWAP_COLORS), result, window)?)?;

        Ok(Self { graph, result, count: Count::default(), copy: ImageCopy::new(context, picture, SWAP_COLORS)? })
    }
}

impl Renderer for GraphRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.graph.execute(frame, &self.count)?;
        assert_eq!(self.count.take(), 2, "chaque passe a reçu ce qu'elles partagent");

        self.copy.draw(frame, self.graph.image(self.result).expect("créée par `execute`"))
    }
}

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

/// La scène passée par `effect`, avec le rouge et le bleu échangés.
fn draw_effect(effect: impl FnOnce(&RenderContext, GraphImage, GraphImage) -> Result<FullScreenPass, VkError> + 'static) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    draw_effect_at((4, 2), effect)
}

/// La même chose, pour un effet qui dépend de la taille de l'image.
fn draw_effect_at(size: (u32, u32), effect: impl FnOnce(&RenderContext, GraphImage, GraphImage) -> Result<FullScreenPass, VkError> + 'static) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    let create = |context: &RenderContext, _, picture| GraphRenderer::new(context, picture, effect);
    // Le GPU dessine encore une frame quand la suivante reprend les mêmes images.
    draw_picture(DeviceDescription::default(), size, create, |_, draw| (0..4).try_for_each(|_| draw(&[])))
}

#[test]
fn each_pass_builds_on_the_previous_ones() -> Result<(), CoreError> {
    let swap = |context: &RenderContext, source, target| FullScreenPass::new(context, "échange", Path::new(SWAP_COLORS), source, target);
    let Some(pixels) = draw_effect(swap)? else { return Ok(()) };
    // Le rouge et le bleu échangés deux fois : la scène telle qu'elle est dessinée, dans le bon sens.
    assert_eq!(pixels[..4], [GREEN, BLUE, BLUE, RED]);
    assert_eq!(pixels[4..], [BLUE, BLUE, BLUE, RED]);
    Ok(())
}

/// Les effets fournis par le moteur, sans aucun fichier du jeu.
#[test]
fn offers_ready_made_effects() -> Result<(), CoreError> {
    let Some(pixels) = draw_effect(FullScreenPass::outline)? else { return Ok(()) };
    assert_eq!(pixels[1], BLACK, "un bord, entre le vert et le bleu");
    assert_eq!(pixels[5], RED, "rien ne change au milieu du bleu, échangé ici avec le rouge");

    let Some(pixels) = draw_effect(FullScreenPass::old_photo)? else { return Ok(()) };
    // Un bleu pur n'est pas très lumineux : un dixième du blanc, teinté en brun.
    let brown = pixels[5];
    assert!([18, 26, 33].iter().zip(brown).all(|(expected, value)| value.abs_diff(*expected) <= 1), "{brown:?}");
    assert!(pixels[4][1] < brown[1], "les coins sont plus sombres");
    Ok(())
}

/// À cette taille, un gros pixel ou une ligne de l'écran cathodique fait 4 pixels.
const RETRO_SIZE: (u32, u32) = (640, 720);

/// Le pixel (x, y) d'une image de cette taille.
fn at(pixels: &[[u8; 4]], x: u32, y: u32) -> [u8; 4] {
    pixels[(y * RETRO_SIZE.0 + x) as usize]
}

#[test]
fn pixel_art_draws_big_pixels_with_few_colors() -> Result<(), CoreError> {
    let Some(pixels) = draw_effect_at(RETRO_SIZE, FullScreenPass::pixel_art)? else { return Ok(()) };
    for y in 0..RETRO_SIZE.1 {
        for x in 0..RETRO_SIZE.0 {
            assert_eq!(at(&pixels, x, y), at(&pixels, x / 4 * 4, y / 4 * 4), "un bloc de 4 a une seule couleur, en ({x}, {y})");
        }
    }
    // Des couleurs déjà permises ne changent pas.
    assert_eq!([at(&pixels, 80, 100), at(&pixels, 300, 100), at(&pixels, 600, 100)], [GREEN, RED, BLUE]);
    Ok(())
}

#[test]
fn crt_bends_the_picture_and_draws_lines() -> Result<(), CoreError> {
    let Some(pixels) = draw_effect_at(RETRO_SIZE, FullScreenPass::crt)? else { return Ok(()) };
    let (width, height) = RETRO_SIZE;
    for (x, y) in [(0, 0), (width - 1, 0), (0, height - 1), (width - 1, height - 1)] {
        assert_eq!(at(&pixels, x, y), BLACK, "les coins sont hors du verre");
    }
    // Le bleu, échangé ici avec le rouge : au centre, une ligne claire toutes les 4 rangées.
    let column: Vec<_> = (356..364).map(|y| at(&pixels, 320, y)[0]).collect();
    assert_eq!(column[..4], column[4..], "les lignes se répètent");
    assert!(column[1] > column[0] && column[2] > column[3], "{column:?}");
    Ok(())
}

/// Laisse `check` se servir du GPU avant la première frame, puis dessine à chaque taille de `sizes`.
fn with_renderer<R: Renderer + 'static>(sizes: &[(u32, u32)], create: impl FnOnce(&RenderContext) -> Result<R, GameError> + 'static) -> Result<(), CoreError> {
    let Some(context) = create_context()? else { return Ok(()) };
    let description = PresenterDescription { width: 64, height: 48, vsync: false, frames_in_flight: 2 };
    let mut presenter = Presenter::new(context, &description, Box::new(|context| Ok(Box::new(create(context)?))))?;
    for (width, height) in sizes {
        presenter.window_resized();
        presenter.draw(*width, *height, &SceneView::default())?;
    }
    drop(presenter);
    assert_no_validation_message();
    Ok(())
}

/// Un `Renderer` qui n'a rien à partager entre ses passes.
struct SimpleRenderer(RenderGraph);

impl Renderer for SimpleRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.0.execute(frame, &())
    }
}

/// Aucune passe de son graphe n'écrit dans la fenêtre.
struct IncompleteRenderer(RenderGraph);

impl Renderer for IncompleteRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let error = self.0.execute(frame, &()).unwrap_err();
        assert!(error.to_string().contains("aucune passe n'écrit dans la fenêtre"), "{error}");
        Ok(())
    }
}

#[test]
fn refuses_a_graph_that_cannot_work() -> Result<(), CoreError> {
    with_renderer(&[(64, 48)], |context| {
        let mut graph = RenderGraph::new(context);
        let (window, depth) = (graph.window(), graph.depth());
        let color = graph.create_image("couleur", FORMAT);
        let other = graph.create_image("autre", FORMAT);
        let other_depth = graph.create_image("autre profondeur", context.depth_format);
        let small = graph.create_reduced_image("petite", FORMAT, 2);
        graph.add_pass(empty(&[], &[color, depth]))?;

        for (pass, reason) in [
            (empty(&[], &[]), "n'écrit aucune image"),
            (empty(&[other], &[window]), "« autre », qu'aucune passe précédente n'écrit"),
            (empty(&[color], &[color]), "lit et écrit l'image « couleur »"),
            (empty(&[depth], &[other]), "« profondeur » du moteur ne peut pas être lue"),
            (empty(&[], &[other, other]), "deux fois la même image"),
            (empty(&[], &[color, depth, other_depth]), "plusieurs profondeurs"),
            (empty(&[], &[other, small]), "tailles différentes"),
        ] {
            let error = graph.add_pass(pass).unwrap_err();
            assert!(matches!(error, CoreError::RenderGraphInvalid { .. }));
            assert!(error.to_string().contains(reason), "{error}");
        }
        // Une passe refusée ne compte pas : `other` n'est toujours pas écrite, et la fenêtre non plus.
        assert!(graph.add_pass(empty(&[other], &[window])).is_err());
        Ok(IncompleteRenderer(graph))
    })
}

/// Une passe lit toujours une image à la taille de la fenêtre.
#[test]
fn follows_the_window_size() -> Result<(), CoreError> {
    struct MeasurePass {
        source: GraphImage,
        target: GraphImage,
        sizes: Rc<RefCell<Vec<(u32, u32)>>>,
    }

    impl<S> Pass<S> for MeasurePass {
        fn name(&self) -> &str {
            "mesure"
        }

        fn reads(&self) -> Vec<GraphImage> {
            vec![self.source]
        }

        fn writes(&self) -> Vec<GraphImage> {
            vec![self.target]
        }

        fn record(&mut self, pass: &PassFrame, _shared: &S) -> Result<(), GameError> {
            let (image, window) = (pass.image(self.source).extent(), pass.frame.size);
            assert_eq!((image.width(), image.height()), (window.width(), window.height()));
            self.sizes.borrow_mut().push((image.width(), image.height()));
            Ok(())
        }
    }

    let sizes = Rc::new(RefCell::new(Vec::new()));
    let seen = sizes.clone();
    const SIZES: [(u32, u32); 4] = [(64, 48), (100, 30), (100, 30), (20, 80)];
    with_renderer(&SIZES, move |context| {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        // Une profondeur créée par le graphe se lit comme une couleur.
        let depth = graph.create_image("profondeur lisible", context.depth_format);
        graph.add_pass(empty(&[], &[depth]))?;
        graph.add_pass(FullScreenPass::new(context, "affichage", Path::new(SWAP_COLORS), depth, window)?)?;
        graph.add_pass(MeasurePass { source: depth, target: window, sizes: seen })?;
        Ok(SimpleRenderer(graph))
    })?;
    assert!(sizes.borrow().is_empty() || *sizes.borrow() == SIZES, "{sizes:?}");
    Ok(())
}
