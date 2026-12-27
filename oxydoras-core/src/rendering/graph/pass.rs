use oxydoras_ext_vulkan::toolkit::image::Image;
use crate::error::GameError;
use crate::rendering::RenderFrame;
use crate::rendering::graph::GraphImage;
use crate::rendering::graph::images::Images;

/// Une étape du rendu : dessiner la scène, appliquer un effet, afficher une interface.
///
/// Elle possède ce qui ne sert qu'à elle, comme son pipeline. Ce qui sert à plusieurs passes, comme les meshes et les textures, est dans `S`,
/// un type choisi par le jeu, que [`RenderGraph::execute`](crate::rendering::graph::RenderGraph::execute) donne à toutes.
///
/// Une passe du jeu cite son type : `impl Pass<Resources> for ScenePass`. Une passe réutilisable, qui n'a besoin de rien, les accepte tous :
/// `impl<S> Pass<S> for FullScreenPass`. Elle marche ainsi dans n'importe quel jeu.
///
/// ```
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame};
/// use oxydoras_ext_vulkan::toolkit::pipeline::Pipeline;
///
/// struct TrianglePass {
///     /// Créé avec `color.format()`.
///     pipeline: Pipeline,
///     color: GraphImage,
/// }
///
/// impl<S> Pass<S> for TrianglePass {
///     fn name(&self) -> &str {
///         "triangle"
///     }
///
///     fn writes(&self) -> Vec<GraphImage> {
///         vec![self.color]
///     }
///
///     fn record(&mut self, PassFrame { frame, .. }: &PassFrame, _shared: &S) -> Result<(), GameError> {
///         frame.commands.bind_graphic_pipeline(&self.pipeline);
///         frame.commands.draw(3, 1, 0, 0);
///         Ok(())
///     }
/// }
/// ```
pub trait Pass<S = ()> {
    /// Pour les mesures de temps, les messages d'erreur, et pour couper la passe en cours de jeu.
    fn name(&self) -> &str;

    /// Les images que ses shaders lisent. Une passe précédente les a écrites.
    ///
    /// Demandé une seule fois, quand la passe est ajoutée au graphe.
    fn reads(&self) -> Vec<GraphImage> {
        Vec::new()
    }

    /// Les images où elle dessine : des couleurs, dans l'ordre des sorties du fragment shader, et une profondeur au plus. Au moins une image.
    ///
    /// Demandé une seule fois, quand la passe est ajoutée au graphe. Plusieurs passes peuvent écrire la même image : chacune dessine par-dessus
    /// les précédentes.
    fn writes(&self) -> Vec<GraphImage>;

    /// Ce que Vulkan interdit pendant le dessin, comme une copie vers le GPU. Appelé pour toutes les passes avant le premier
    /// [`record`](Self::record).
    fn prepare(&mut self, _frame: &RenderFrame, _shared: &S) -> Result<(), GameError> {
        Ok(())
    }

    /// Dessine. Le graphe a déjà appelé `begin_rendering` sur les images de [`writes`](Self::writes), réglé le viewport et le scissor, et
    /// appellera `end_rendering`.
    fn record(&mut self, frame: &PassFrame, shared: &S) -> Result<(), GameError>;
}

/// Ce que reçoit une passe pour dessiner.
#[derive(Debug, Clone, Copy)]
pub struct PassFrame<'a> {
    pub frame: &'a RenderFrame<'a>,
    pub(super) images: &'a Images,
    pub(super) reads: &'a [GraphImage],
}

impl<'a> PassFrame<'a> {
    /// Une image que la passe lit, à lier à un descriptor set de la frame. À redemander à chaque frame : l'image change avec la fenêtre.
    ///
    /// # Panics
    /// Si la passe ne l'a pas citée dans [`Pass::reads`] : rien ne garantirait que son contenu soit prêt.
    pub fn image(&self, id: GraphImage) -> &'a Image {
        assert!(self.reads.contains(&id), "la passe lit l'image « {} » sans l'avoir citée dans `Pass::reads`", self.images.name(id));
        self.images.get(id).expect("créée au début de la frame")
    }
}
