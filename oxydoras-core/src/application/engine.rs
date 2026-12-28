use std::ffi::{CString, c_void};
use std::time::{Duration, Instant};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::context::instance::{DebuggerDescription, Instance};
use oxydoras_ext_vulkan::toolkit::context::surface::Surface;
use oxydoras_ext_vulkan::toolkit::context::{Context, ContextDescription};
use oxydoras_ext_vulkan::toolkit::vk::{KHR_WIN32_SURFACE_NAME, VkLibrary, VkName, VkVulkan};
use tracing::warn;
use winit::dpi::PhysicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle, Win32WindowHandle};
use winit::window::Window;
use crate::application::config::{EngineConfig, WindowConfig};
use crate::error::CoreError;
use crate::application::frame_clock::FrameClock;
use crate::application::game_state::{FrameContext, GameState, GameStateManager};
use crate::input::Input;
use crate::rendering::{CreateRenderer, Presenter, PresenterDescription};
use crate::scene::SceneView;
use crate::application::stats::StatService;

/// Les étapes d'une frame, dans [`stats`](crate::application::stats).
const INPUT: &str = "entrées";
const SIMULATION: &str = "simulation";
const VIEW: &str = "vue";
const RENDER: &str = "rendu";
const GPU_WAIT: &str = "attente du GPU";

/// Ce qui existe quand la fenêtre est ouverte.
///
/// Rust détruit les champs dans l'ordre où ils sont écrits : le rendu, puis la fenêtre dont il dépend.
pub(super) struct Engine {
    presenter: Presenter,
    window: Window,

    pub(super) input: Input,
    states: GameStateManager,
    stats: StatService,
    clock: FrameClock,

    frame_index: u64,
    /// Le début de la frame précédente. `None` au démarrage et après une pause : le temps passé ne compte pas.
    last_frame: Option<Instant>,
}

impl Engine {
    /// La fenêtre ne doit pas être réduite : Vulkan refuse de préparer des images sans surface.
    pub(super) fn new(window: Window, config: &EngineConfig, initial_state: Box<dyn GameState>, create_renderer: CreateRenderer, stats: StatService) -> Result<Self, CoreError> {
        let context = create_context(&window, config)?;

        let size = window.inner_size();
        let description = PresenterDescription {
            width: size.width,
            height: size.height,
            vsync: config.renderer.enable_vsync,
            frames_in_flight: config.renderer.frames_in_flight,
        };
        let presenter = Presenter::new(context, &description, create_renderer)?.with_stat_service(stats.clone()).with_upload_budget(u64::from(config.renderer.upload_budget) * 1024 * 1024);
        // L'ordre d'affichage : la première frame n'a pas de simulation, qui arriverait sinon après les autres.
        for step in [INPUT, SIMULATION, VIEW, RENDER, GPU_WAIT] {
            stats.record_cpu(step, Duration::ZERO);
        }
        let states = GameStateManager::new(initial_state)?;
        window.request_redraw();

        Ok(Self {
            presenter,
            window,
            input: Input::default(),
            states,
            stats,
            clock: FrameClock::default(),
            frame_index: 0,
            last_frame: None,
        })
    }

    /// `false` : la pile d'états est vide, le jeu est fini.
    pub(super) fn run_frame(&mut self) -> Result<bool, CoreError> {
        // Fenêtre réduite : le jeu s'arrête aussi, et `window_resized` le relance.
        let size = self.window.inner_size();
        if is_minimized(&self.window) {
            self.last_frame = None;
            return Ok(true);
        }

        let now = Instant::now();
        let elapsed = match self.last_frame {
            Some(last_frame) => {
                // Les mesures en cours sont celles de la frame précédente, qui a duré jusqu'à maintenant.
                self.stats.end_frame(now - last_frame);
                now - last_frame
            }
            None => Duration::ZERO,
        };
        self.last_frame = Some(now);

        // La simulation limite elle-même son retard. Ce qui avance à chaque image doit suivre la même règle.
        let visible_elapsed = elapsed.min(self.clock.max_elapsed());
        let frame = FrameContext {
            index: self.frame_index,
            elapsed: visible_elapsed,
            input: self.input.take_view(),
            scale_factor: self.window.scale_factor() as f32,
            stats: self.stats.latest(),
        };
        {
            let _timer = self.stats.scoped_timer(INPUT);
            self.states.input(&frame)?;
        }
        for _ in 0..self.clock.advance(elapsed) {
            let _timer = self.stats.scoped_timer(SIMULATION);
            self.states.update(self.clock.step())?;
        }
        if !self.states.is_running() {
            return Ok(false);
        }

        let view = {
            let _timer = self.stats.scoped_timer(VIEW);
            SceneView { frame, ..self.states.build_view(self.clock.interpolation())? }
        };
        {
            let _timer = self.stats.scoped_timer(RENDER);
            self.presenter.draw(size.width, size.height, &view)?;
        }
        self.frame_index += 1;

        // Attendre le GPU maintenant, et non au début de la frame suivante : winit transmet les événements entre les deux, et le jeu
        // lira donc les plus récents.
        let _timer = self.stats.scoped_timer(GPU_WAIT);
        self.presenter.wait_for_next_frame()?;
        self.window.request_redraw();
        Ok(true)
    }

    pub(super) fn window_resized(&mut self) {
        self.presenter.window_resized();
        self.window.request_redraw();
    }

    /// Prévient chaque état, puis détruit tout.
    pub(super) fn close(mut self) -> Result<(), CoreError> {
        self.states.clear()
    }
}

/// Sous Windows, une fenêtre réduite n'a plus de surface.
pub(super) fn is_minimized(window: &Window) -> bool {
    let size = window.inner_size();
    size.width == 0 || size.height == 0
}

pub(super) fn create_window(event_loop: &ActiveEventLoop, config: &WindowConfig) -> Result<Window, CoreError> {
    let attributes = Window::default_attributes().with_title(&config.title).with_inner_size(PhysicalSize::new(config.width, config.height)).with_maximized(config.maximized).with_resizable(config.resizable);
    event_loop.create_window(attributes).map_err(|cause| CoreError::WindowCreationError { cause })
}

fn create_context(window: &Window, config: &EngineConfig) -> Result<Context, CoreError> {
    // Le binding ne sait créer que des surfaces Windows.
    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|handle| handle.as_raw()) else {
        return Err(CoreError::WindowSystemNotSupported);
    };

    // Un titre peut contenir un caractère nul, pas un texte de Vulkan.
    let application_name = CString::new(config.window.title.replace('\0', "")).unwrap_or_default();
    let vulkan = VkVulkan::new(VkLibrary::system().map_err(VkError::from)?).map_err(VkError::from)?;
    let description = ContextDescription {
        application_name: &application_name,
        application_version: 1,
        surface_extensions: &[VkName::new(KHR_WIN32_SURFACE_NAME)],
        // Le bindless range toutes les textures dans un seul tableau : voir `GpuTextures`. Les GPU en Vulkan 1.3 des PC le proposent.
        device: DeviceDescription {
            use_bindless_descriptor: true,
            prefer_draw_indirect: config.renderer.enable_indirect_draw,
            ..Default::default()
        },
        debugger: create_debugger(&vulkan, config)?,
    };
    Ok(Context::new(&vulkan, &description, |instance| create_surface(instance, &handle))?)
}

/// Sans le SDK Vulkan, le jeu démarre quand même : un fichier de configuration écrit pendant le développement peut arriver chez un joueur.
fn create_debugger(vulkan: &VkVulkan, config: &EngineConfig) -> Result<Option<DebuggerDescription>, VkError> {
    if !config.renderer.enable_debugging {
        return Ok(None);
    }
    if !Instance::has_validation_layers(vulkan)? {
        warn!("`renderer.enable_debugging` est ignoré : les validation layers sont absentes. Elles viennent avec le SDK Vulkan.");
        return Ok(None);
    }
    Ok(Some(DebuggerDescription::default()))
}

/// La surface relie Vulkan à la fenêtre Windows.
fn create_surface(instance: &Instance, handle: &Win32WindowHandle) -> Result<Surface, VkError> {
    let hinstance = handle.hinstance.expect("winit donne toujours hinstance").get() as *mut c_void;
    let hwnd = handle.hwnd.get() as *mut c_void;

    // SAFETY: la fenêtre est ouverte, et `Engine` la garde plus longtemps que le rendu, donc que la surface.
    unsafe { Surface::from_win32(instance, hinstance, hwnd) }
}
