//! Exemple : dessiner une scène en HDR, où la lumière dépasse 1, puis la ramener à ce qu'un écran affiche.
//!
//! Le jeu choisit la courbe et l'exposition dans la `SceneView`, et peut les changer à chaque frame.

mod common;
#[path = "common/image_copy.rs"]
mod image_copy;
#[path = "common/picture.rs"]
mod picture;

use std::path::Path;

use image_copy::ImageCopy;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;
use oxydoras_core::rendering::{HDR_FORMAT, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::{SceneView, ToneCurve, ToneMapping};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use picture::{FORMAT, Picture, draw_views};

/// Six colonnes : un gris à 0,5, un blanc à 1, un blanc à 5, un orange à (2 ; 0,5 ; 0,05), une lumière infinie et du noir.
const BRIGHT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/bright.frag.spv");
const COPY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/copy.frag.spv");

/// `FullScreenPass` lit toujours une image. `bright.frag` n'en a pas besoin : celle-ci reste vide.
struct BlankPass(GraphImage);

impl<S> Pass<S> for BlankPass {
    fn name(&self) -> &str {
        "vide"
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.0]
    }

    fn record(&mut self, _frame: &PassFrame, _shared: &S) -> Result<(), GameError> {
        Ok(())
    }
}

struct HdrRenderer {
    graph: RenderGraph,
    result: GraphImage,
    copy: ImageCopy,
}

impl HdrRenderer {
    fn new(context: &RenderContext, picture: Picture) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let blank = graph.create_image("vide", FORMAT);
        let scene = graph.create_image("scène", HDR_FORMAT);
        let result = graph.create_image("résultat", FORMAT);
        graph.add_pass(BlankPass(blank))?;
        graph.add_pass(FullScreenPass::new(context, "lumières", Path::new(BRIGHT), blank, scene)?)?;
        graph.add_pass(FullScreenPass::tone_mapping(context, scene, result)?)?;
        graph.add_pass(FullScreenPass::new(context, "affichage", Path::new(COPY), result, window)?)?;
        Ok(Self { graph, result, copy: ImageCopy::new(context, picture, COPY)? })
    }
}

impl Renderer for HdrRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.graph.execute(frame, &())?;
        self.copy.draw(frame, self.graph.image(self.result).expect("créée par `execute`"))
    }
}

/// Dessine avec d'autres réglages, puis avec `tone_mapping`, et compare la dernière image aux couleurs attendues.
fn check(tone_mapping: ToneMapping, expected: [[u8; 3]; 6]) -> Result<(), CoreError> {
    let create = |context: &RenderContext, _, picture| HdrRenderer::new(context, picture);
    let pixels = draw_views(DeviceDescription::default(), (6, 1), create, |_, draw| {
        draw(&SceneView { tone_mapping: ToneMapping { exposure: 3.0, ..Default::default() }, ..Default::default() })?;
        draw(&SceneView { tone_mapping, ..Default::default() })
    })?;
    let Some(pixels) = pixels else { return Ok(()) };
    for (column, (pixel, expected)) in pixels.iter().zip(expected).enumerate() {
        assert!(expected.iter().zip(pixel).all(|(expected, value)| value.abs_diff(*expected) <= 1), "{tone_mapping:?}, colonne {column} : {pixel:?} au lieu de {expected:?}");
    }
    Ok(())
}

// Les couleurs attendues viennent des formules, calculées à part en Python.

#[test]
fn reinhard_keeps_details_everywhere() -> Result<(), CoreError> {
    check(ToneMapping { curve: ToneCurve::Reinhard, exposure: 0.0 }, [[85; 3], [128; 3], [213; 3], [170, 85, 12], [255; 3], [0; 3]])
}

#[test]
fn aces_adds_contrast() -> Result<(), CoreError> {
    check(ToneMapping { curve: ToneCurve::Aces, exposure: 0.0 }, [[157; 3], [205; 3], [251; 3], [233, 157, 11], [255; 3], [0; 3]])
}

#[test]
fn neutral_keeps_material_colors() -> Result<(), CoreError> {
    let expected = [[117; 3], [222; 3], [252; 3], [245, 83, 34], [255; 3], [0; 3]];
    check(ToneMapping { curve: ToneCurve::Neutral, exposure: 0.0 }, expected)?;
    // C'est le réglage d'un jeu qui ne choisit rien.
    check(ToneMapping::default(), expected)
}

/// Une exposition de -1 divise la lumière par deux, avant la courbe : le blanc à 1 devient le gris à 0,5.
#[test]
fn exposure_changes_the_light() -> Result<(), CoreError> {
    check(ToneMapping { curve: ToneCurve::Neutral, exposure: -1.0 }, [[54; 3], [117; 3], [247; 3], [223, 55, 4], [255; 3], [0; 3]])
}
