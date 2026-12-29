use crate::error::GameError;
use crate::rendering::debug::StatsPanel;
use crate::rendering::debug::stats_window::stats_window_on_the_right;
use crate::rendering::graph::{GpuTimers, RenderGraph};
use crate::rendering::passes::GuiPass;
use crate::rendering::{RenderContext, RenderFrame, Renderer};

/// Mesure un [`Renderer`] qui n'a pas de render graph, et ajoute la fenêtre de [`StatsPanel`] par-dessus son image : F1 l'ouvre et la ferme.
///
/// Un `Renderer` qui a un render graph n'en a pas besoin : le graphe mesure déjà chaque passe, et il suffit d'un [`StatsPanel`] dans sa
/// [`GuiPass`]. S'il en a une, ne pas ajouter `StatsOverlay` : Dear ImGui n'accepte qu'une interface à la fois.
///
/// ```no_run
/// use oxydoras_core::application::Application;
/// use oxydoras_core::application::config::EngineConfig;
/// use oxydoras_core::application::game_state::GameState;
/// use oxydoras_core::error::{CoreError, GameError};
/// use oxydoras_core::rendering::debug::StatsOverlay;
/// use oxydoras_core::rendering::{RenderFrame, Renderer};
///
/// struct TriangleRenderer;
///
/// impl Renderer for TriangleRenderer {
///     fn render(&mut self, _frame: &RenderFrame) -> Result<(), GameError> {
///         Ok(()) // ... dessine dans `frame.image`
///     }
/// }
///
/// fn run(state: Box<dyn GameState>) -> Result<(), CoreError> {
///     Application::new(EngineConfig::default(), state, |context| Ok(Box::new(StatsOverlay::new(context, TriangleRenderer)?))).run()
/// }
/// ```
///
/// Le temps du `Renderer` s'appelle `rendu::commandes` sur le CPU, et `scène` sur le GPU.
pub struct StatsOverlay<R> {
    renderer: R,
    gpu_timers: GpuTimers,
    /// Seulement la fenêtre des mesures. Fermée, elle ne coûte rien : ce graphe ne s'exécute pas.
    interface: RenderGraph,
    is_open: bool,
}

/// Rangé sous `rendu`, l'étape du moteur dont il fait partie.
const CPU_TIMER: &str = "rendu::commandes";
const GPU_TIMER: &str = "scène";

impl<R: Renderer> StatsOverlay<R> {
    pub fn new(context: &RenderContext, renderer: R) -> Result<Self, GameError> {
        let mut interface = RenderGraph::over_window(context);
        interface.add_pass(GuiPass::new(context, interface.window(), |ui, view| stats_window_on_the_right(ui, &view.frame.stats))?)?;
        Ok(Self { renderer, gpu_timers: GpuTimers::new(context), interface, is_open: false })
    }
}

impl<R: Renderer> Renderer for StatsOverlay<R> {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        for time in self.gpu_timers.start(frame, 1)? {
            frame.stats.record_gpu(GPU_TIMER, time);
        }
        let timer = frame.stats.scoped_timer(CPU_TIMER);
        self.renderer.render(frame)?;
        drop(timer);
        self.gpu_timers.end_pass(frame)?;

        self.is_open ^= frame.view.frame.input.is_key_pressed(StatsPanel::KEY);
        if self.is_open {
            self.interface.execute(frame, &())?;
        }
        Ok(())
    }
}
