use std::sync::{Mutex, PoisonError};
use dear_imgui_rs::FrameError;
use dear_imgui_rs::render::{DrawDataSnapshot, FrameSnapshot, TextureFeedback, TextureRequest};

/// L'interface d'une frame, prête à dessiner : des triangles, et les textures à créer ou à changer avant.
///
/// Peut passer dans un autre thread, comme le reste de la [`SceneView`](crate::scene::SceneView).
#[derive(Debug)]
pub struct GuiFrame {
    snapshot: FrameSnapshot,
    /// Ce que le rendu a fait de chaque demande de texture. `None` si l'interface n'a pas été dessinée.
    feedback: Mutex<Option<Vec<TextureFeedback>>>,
}

impl GuiFrame {
    pub(super) fn new(snapshot: FrameSnapshot) -> Self {
        Self { snapshot, feedback: Mutex::new(None) }
    }

    pub(crate) fn draw_data(&self) -> &DrawDataSnapshot {
        self.snapshot.draw_data()
    }

    pub(crate) fn texture_requests(&self) -> &[TextureRequest] {
        self.snapshot.texture_requests()
    }

    /// Une réponse par demande, dans le même ordre.
    pub(crate) fn answer(&self, feedback: Vec<TextureFeedback>) {
        *self.feedback.lock().unwrap_or_else(PoisonError::into_inner) = Some(feedback);
    }

    /// Sans réponse, la frame est abandonnée, et les demandes reviendront à la suivante.
    pub(super) fn commit(self) -> Result<(), FrameError> {
        self.feedback.into_inner().unwrap_or_else(PoisonError::into_inner).map_or(Ok(()), |feedback| self.snapshot.commit(feedback))
    }
}
