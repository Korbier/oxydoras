use std::path::Path;
use std::time::Duration;
use tracing::Level;
use tracing_subscriber::{filter, fmt};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use oxydoras_core::application::application::Application;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::engine_context::EngineContext;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_core::game_state::game_state::GameState;
use oxydoras_core::game_state::game_state_command::GameStateCommand;
use oxydoras_example::example_renderer::ExampleRenderer;

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    let (non_blocking, _guard) = tracing_appender::non_blocking(std::io::stdout());
    tracing_subscriber::registry()
        .with(fmt::Layer::default().with_writer(non_blocking))
        .with(filter::Targets::new().with_target("oxydoras_core::engine::services::config_service", Level::TRACE))
        .init();

    Application::new(
        Path::new("oxydoras-example/resources/config-default.toml"),
        Box::new(GameStateA{}),
        Box::new(ExampleRenderer{})
    )?.run()

}


pub struct GameStateA {}

impl GameState for GameStateA {

    fn on_enter(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        println!("[A] ENTERED");
        Ok(())
    }

    fn on_exit(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        println!("[A] EXITED");
        Ok(())
    }

    fn input(&mut self, _engine: &mut EngineContext, frame: &mut FrameContext) -> Result<(), CoreError> {

        let input_view = &frame.input;

        if input_view.is_key_pressed(32) {
            frame.commands.state_commands.push(GameStateCommand::Push(Box::new(GameStateB{})));
        }

        if input_view.is_key_pressed(257) {
            frame.commands.state_commands.push(GameStateCommand::Pop);
        }

        Ok(())

    }

    fn update(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext, _dt: Duration) -> Result<(), CoreError> {
        Ok(())
    }

    fn build_views(&mut self, _frame: &mut FrameContext,) -> Result<(), CoreError> {
        Ok(())
    }

    fn execute_commands(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext) -> Result<(), CoreError> {
        Ok(())
    }

}

pub struct GameStateB {}

impl GameState for GameStateB {

    fn on_enter(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        println!("[B] ENTERED");
        Ok(())
    }

    fn on_exit(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        println!("[B] EXITED");
        Ok(())
    }

    fn input(&mut self, _engine: &mut EngineContext, frame: &mut FrameContext) -> Result<(), CoreError> {

        let input_view = &frame.input;

        if input_view.is_key_pressed(32) {
            frame.commands.state_commands.push(GameStateCommand::Pop);
        }

        Ok(())

    }

    fn update(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext, _dt: Duration) -> Result<(), CoreError> {
        Ok(())
    }

    fn build_views(&mut self, _frame: &mut FrameContext,) -> Result<(), CoreError> {
        Ok(())
    }

    fn execute_commands(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext) -> Result<(), CoreError> {
        Ok(())
    }

}