use std::path::Path;
use crate::common::error::CoreError;
use crate::engine::engine::Engine;
use crate::engine::services::renderer_service::renderer_trait::RendererTrait;
use crate::game_state::game_state::GameState;

pub struct Application {
    engine: Engine,
}

impl Application {

    pub fn new<P: AsRef<Path>>(
        path: P,
        initial_state: Box<dyn GameState>,
        renderer: Box<dyn RendererTrait>)
    -> Result<Self, CoreError> {

        Ok(Application{
            engine: Engine::new(path, initial_state, renderer)?
        })

    }

}

impl Application {

    pub fn run(&mut self) -> Result<(), CoreError> {
        self.engine.run()

    }

}
