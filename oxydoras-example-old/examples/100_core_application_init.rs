use std::path::Path;
use oxydoras_core::application::application::Application;
use oxydoras_core::common::error::CoreError;
use oxydoras_example::example_game_state::ExampleGameState;
use oxydoras_example::example_renderer::ExampleRenderer;

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    Application::new(
        Path::new("oxydoras-example/resources/config-default.toml"),
        Box::new(ExampleGameState{}),
        Box::new(ExampleRenderer{})
    )?.run()

}
