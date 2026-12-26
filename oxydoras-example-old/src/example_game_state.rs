use std::time::Duration;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::engine_context::EngineContext;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_core::game_state::game_state::GameState;

pub struct ExampleGameState {}

impl GameState for ExampleGameState {

    fn on_enter(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        Ok(())
    }

    fn on_exit(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        Ok(())
    }

    fn input(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext) -> Result<(), CoreError> {
        Ok(())
    }

    fn update(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext, _dt: Duration) -> Result<(), CoreError> {
        Ok(())
    }

    fn build_views(&mut self, _frame: &mut FrameContext) -> Result<(), CoreError> {
        Ok(())
    }

    fn execute_commands(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext)  -> Result<(), CoreError> {
        Ok(())
    }
}