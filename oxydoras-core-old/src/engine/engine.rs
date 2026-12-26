use std::path::Path;
use std::time::Duration;
use tracing::trace;
use crate::common::error::CoreError;
use crate::engine::engine_context::EngineContext;
use crate::game_state::game_state_manager::GameStateManager;
use crate::common::time::TimeUtils;
use crate::engine::services::renderer_service::renderer_trait::RendererTrait;
use crate::engine::services::stat_service::stat_dashboard::{ConsoleDashboard, DASHBOARD_RENDERER_FRAME_MS};
use crate::frame::frame_context::FrameContext;
use crate::game_state::game_state::GameState;

const DEFAULT_FIXED_TIMESTEP_MS: Duration = Duration::from_nanos(16_666_667); // 60 Hz

// Cap lag to avoid the "spiral of death" when a frame takes too long.
// At most 5 consecutive fixed updates are allowed per render frame.
const MAX_LAG_MULTIPLIER: u32 = 5;

pub struct Engine {
    pub engine_context: EngineContext,
    pub game_state_manager: GameStateManager,
    stat_dashboard: ConsoleDashboard,
}

impl Engine {

    pub fn new<P: AsRef<Path>>(
        config_path: P,
        initial_state: Box<dyn GameState>,
        renderer: Box<dyn RendererTrait>,
    ) -> Result<Self, CoreError> {

        let mut engine_context = EngineContext::new(config_path, renderer)?;
        let game_state_manager = GameStateManager::new(&mut engine_context, initial_state)?;

        Ok(Self {
            engine_context,
            game_state_manager,
            stat_dashboard: ConsoleDashboard::new(),
        })
    }
}

impl Engine {

    pub fn run(&mut self) -> Result<(), CoreError> {

        let mut previous_time = TimeUtils::current_time_millis();
        let mut accumulator = Duration::ZERO;
        let mut frame_index = 0u64;

        self.engine_context.setup()?;

        while self.game_state_manager.is_running() && !self.engine_context.window_service.should_close() {

            //Affichage des statistiques
            let stats_snapshot = self.engine_context.stat_service.snapshot();

            if self.engine_context.config_service.config.enable_stat_dashboard {
                self.stat_dashboard.render(&stats_snapshot);
            }

            let _timer = self.engine_context.stat_service.scoped_timer("Engine::all");

            // Calcul du temps écoulé
            let current_time = TimeUtils::current_time_millis();
            let frame_time = current_time.duration_since(previous_time);

            previous_time = current_time;
            accumulator += frame_time;

            let max_lag = DEFAULT_FIXED_TIMESTEP_MS * MAX_LAG_MULTIPLIER;
            if accumulator > max_lag {
                trace!("Frame took too long ({:.2}ms), capping lag from {:.2}ms to {:.2}ms", frame_time.as_millis(), accumulator.as_millis(), max_lag.as_millis());
                accumulator = max_lag;
            }

            // Phase input
            let mut frame = {

                let _timer = self.engine_context.stat_service.scoped_timer("Engine::input");

                // Poll des événements OS
                self.engine_context.input_service.begin_frame();
                self.engine_context.window_service.poll_events();

                let mut frame = FrameContext::new( frame_index, frame_time, self.engine_context.input_service.snapshot(),);
                self.game_state_manager.input(&mut self.engine_context, &mut frame, )?;

                //Link des stats
                frame.stats_snapshot = Some(stats_snapshot);

                frame

            };

            // Update à pas fixe
            {
                let _timer = self.engine_context.stat_service.scoped_timer("Engine::update-fixed");

                while accumulator >= DEFAULT_FIXED_TIMESTEP_MS {
                    self.game_state_manager.update(&mut self.engine_context, &mut frame, DEFAULT_FIXED_TIMESTEP_MS, )?;
                    accumulator -= DEFAULT_FIXED_TIMESTEP_MS;
                }

                // Facteur d'interpolation pour le rendu
                frame.set_interpolation_alpha(accumulator.as_secs_f32() / DEFAULT_FIXED_TIMESTEP_MS.as_secs_f32(),);

            }

            // Construction des SceneView
            {
                let _timer = self.engine_context.stat_service.scoped_timer("Engine::build-scene-view");
                self.game_state_manager.build_views( &mut self.engine_context, &mut frame,)?;
            }

            // Rendering
            {
                let _timer = self.engine_context.stat_service.scoped_timer(DASHBOARD_RENDERER_FRAME_MS);
                self.engine_context.renderer_service.render(&self.engine_context.asset_service, &mut frame, )?;
            }

            {
                let _timer = self.engine_context.stat_service.scoped_timer("Engine::execute-commands");
                self.game_state_manager.execute_commands(&mut self.engine_context, &mut frame, )?;
            }

            frame_index += 1;

        }

        self.engine_context.destroy()?;

        Ok(())

    }

}

impl Engine {

    pub fn game_state_manager(&mut self) -> & GameStateManager {
        &self.game_state_manager
    }

    pub fn game_state_manager_mut(&mut self) -> &mut GameStateManager {
        &mut self.game_state_manager
    }

}
