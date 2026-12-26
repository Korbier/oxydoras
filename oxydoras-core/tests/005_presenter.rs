//! Exemple : dessiner des frames avec un `Renderer`, sans fenêtre.
//!
//! Un jeu passe par `Application`, qui crée le `Presenter` avec la fenêtre. Ici, la surface vient de `VK_EXT_headless_surface` :
//! elle se comporte comme une fenêtre, mais n'affiche rien. Les tests sont ignorés si le pilote ne la propose pas.

#[path = "../../oxydoras-vulkan/tests/common/mod.rs"]
mod common;

use std::cell::RefCell;
use std::ffi::{CStr, c_void};
use std::rc::Rc;
use std::sync::Mutex;

use common::{EXT_HEADLESS_SURFACE_NAME, create_headless_surface, extension_available, load_vulkan};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::Vec3;
use oxydoras_core::render::{Presenter, PresenterDescription, RenderFrame, Renderer};
use oxydoras_core::scene::{Camera, Cameras, SceneView};
use oxydoras_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_vulkan::toolkit::context::instance::DebuggerDescription;
use oxydoras_vulkan::toolkit::context::surface::Surface;
use oxydoras_vulkan::toolkit::context::{Context, ContextDescription};
use oxydoras_vulkan::toolkit::vk::{VkBool32, VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT, VkDebugUtilsMessengerCallbackDataEXT, VkImageLayout, VkName, VkRenderingAttachmentInfo};

const BACKGROUND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const DESCRIPTION: PresenterDescription = PresenterDescription { width: 64, height: 48, vsync: true, frames_in_flight: 2 };

/// Les fautes signalées par les validation layers, dans tous les tests de ce fichier.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(_: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
    let message = unsafe { CStr::from_ptr((*data).p_message) };
    if let Ok(mut messages) = MESSAGES.lock() {
        messages.push(message.to_string_lossy().into_owned());
    }
    VkBool32::VK_FALSE
}

fn assert_no_validation_message() {
    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
}

/// `None` si le pilote ne propose pas de surface sans fenêtre.
fn create_context() -> Result<Option<Context>, CoreError> {
    let vulkan = load_vulkan();
    if !extension_available(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
        return Ok(None);
    }

    let description = ContextDescription {
        application_name: c"test du presenter",
        application_version: 1,
        surface_extensions: &[VkName::new(EXT_HEADLESS_SURFACE_NAME)],
        device: DeviceDescription::default(),
        // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
        debugger: Some(unsafe { DebuggerDescription::new(receive) }),
    };
    // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
    let context = Context::new(&vulkan, &description, |instance| unsafe { Surface::from_handle(instance, create_headless_surface(instance.raw().vulkan(), &instance.raw().handle())) })?;
    Ok(Some(context))
}

fn camera() -> Camera {
    Camera::new(Vec3::new(1.0, 2.0, 3.0))
}

/// Remplit l'image d'une couleur, et note la taille et le numéro de chaque frame.
struct ClearRenderer {
    frames: Rc<RefCell<Vec<(u32, u32, usize)>>>,
}

impl Renderer for ClearRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.frames.borrow_mut().push((frame.size.width(), frame.size.height(), frame.index));
        // La vue donnée à `draw` arrive jusqu'ici, et les tailles de ce test ont toutes la même forme.
        assert_eq!(*frame.view.cameras.main(), camera());
        assert_eq!(frame.aspect_ratio(), 64.0 / 48.0);

        frame.commands.transition_image_layout(frame.image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        frame.commands.begin_rendering(&frame.size, None, &[VkRenderingAttachmentInfo::color(frame.image.image_view_handle(), BACKGROUND)]);
        frame.commands.end_rendering();
        Ok(())
    }
}

#[test]
fn draws_frames_and_follows_the_window() -> Result<(), CoreError> {
    let Some(context) = create_context()? else { return Ok(()) };
    let view = SceneView { cameras: Cameras::new(camera()) };
    let frames = Rc::new(RefCell::new(Vec::new()));
    let renderer = ClearRenderer { frames: frames.clone() };
    let mut presenter = Presenter::new(
        context,
        &DESCRIPTION,
        Box::new(|context| {
            assert_eq!(context.frames_in_flight, 2);
            Ok(Box::new(renderer))
        }),
    )?;

    // Les deux frames en vol servent à tour de rôle.
    for _ in 0..3 {
        presenter.draw(64, 48, &view)?;
        presenter.wait_for_next_frame()?;
    }
    assert_eq!(frames.take(), [(64, 48, 0), (64, 48, 1), (64, 48, 0)]);

    // La fenêtre est réduite : rien n'est dessiné.
    presenter.window_resized();
    presenter.draw(0, 0, &view)?;
    assert_eq!(frames.take(), []);

    // Elle est rouverte, plus grande.
    presenter.draw(128, 96, &view)?;
    presenter.draw(128, 96, &view)?;
    assert_eq!(frames.take(), [(128, 96, 1), (128, 96, 0)]);

    // Pas de `wait_idle` ici : `Presenter` attend le GPU avant de détruire quoi que ce soit.
    drop(presenter);
    assert_no_validation_message();
    Ok(())
}

#[test]
fn passes_on_the_errors_of_the_renderer() -> Result<(), CoreError> {
    struct BrokenRenderer;

    impl Renderer for BrokenRenderer {
        fn render(&mut self, _: &RenderFrame) -> Result<(), GameError> {
            Err("texture introuvable".into())
        }
    }

    let view = SceneView::default();

    // Pendant le dessin. La destruction qui suit ne doit pas attendre une frame jamais envoyée.
    let Some(context) = create_context()? else { return Ok(()) };
    let mut presenter = Presenter::new(context, &DESCRIPTION, Box::new(|_| Ok(Box::new(BrokenRenderer))))?;
    assert!(matches!(presenter.draw(64, 48, &view), Err(CoreError::Game { cause }) if cause.to_string() == "texture introuvable"));
    presenter.wait_for_next_frame()?;
    drop(presenter);

    // Dès la création.
    let Some(context) = create_context()? else { return Ok(()) };
    let result = Presenter::new(context, &DESCRIPTION, Box::new(|_| Err("shader introuvable".into())));
    assert!(matches!(result, Err(CoreError::Game { cause }) if cause.to_string() == "shader introuvable"));

    assert_no_validation_message();
    Ok(())
}
