use std::sync::Arc;
use dear_imgui_winit::{HiDpiMode, WinitPlatform};
use winit::event::WindowEvent;
use winit::window::Window;
use crate::error::CoreError;
use crate::gui::{Gui, GuiFrame, Ui, gui_error};

/// Relie l'interface à la fenêtre : la taille, le clavier, la souris et la forme du curseur.
pub(super) struct WindowGui {
    // Détruit avant `gui`, dont il dépend.
    platform: WinitPlatform,
    gui: Gui,
    window: Arc<Window>,
}

impl WindowGui {
    pub(super) fn new(window: &Arc<Window>) -> Result<Self, CoreError> {
        let mut gui = Gui::new()?;
        let mut platform = WinitPlatform::new(gui.context_mut()).map_err(gui_error)?;
        // Sur un écran réglé à 150 %, les panneaux grandissent aussi.
        platform.attach_window(window.clone(), HiDpiMode::Default, gui.context_mut()).map_err(gui_error)?;
        Ok(Self { platform, gui, window: window.clone() })
    }

    /// Transmet un événement à l'interface. `true` si elle le garde pour elle : un clic sur un panneau, ou du texte tapé dans un champ.
    ///
    /// Un relâchement n'est jamais gardé. Le jeu a peut-être reçu l'appui, avant que la souris n'arrive sur un panneau : sans cela, la touche
    /// resterait enfoncée pour lui.
    pub(super) fn window_event(&mut self, event: &WindowEvent) -> Result<bool, CoreError> {
        self.platform.handle_window_event(self.gui.context_mut(), self.window.id(), event).map_err(gui_error)?;
        let io = self.gui.context_mut().io();
        Ok(match event {
            WindowEvent::KeyboardInput { event, .. } => event.state.is_pressed() && io.want_capture_keyboard(),
            WindowEvent::MouseInput { state, .. } => state.is_pressed() && io.want_capture_mouse(),
            WindowEvent::MouseWheel { .. } => io.want_capture_mouse(),
            _ => false,
        })
    }

    pub(super) fn build(&mut self, build: impl FnOnce(&Ui) -> Result<(), CoreError>) -> Result<Arc<GuiFrame>, CoreError> {
        let Self { platform, gui, window } = self;
        platform.prepare_frame(gui.context_mut(), window).map_err(gui_error)?;
        gui.build(|ui| {
            build(ui)?;
            // La forme du curseur, par exemple au bord d'un panneau.
            platform.prepare_render(ui, window).map_err(gui_error)
        })
    }

    pub(super) fn finish(&mut self, frame: Arc<GuiFrame>) -> Result<(), CoreError> {
        self.gui.finish(frame)
    }
}
