use std::time::Duration;
use std::path::PathBuf;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::engine_context::EngineContext;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_core::game_state::game_state::GameState;
use oxydoras_core::game_state::scene::command::scene_command_executor::SceneCommandExecutor;
use oxydoras_core::game_state::scene::scene::{Scene, SceneDescription};
use crate::gamestate::camera::top_down_camera_controller::TopDownCameraController;
use crate::gamestate::level::level_loader::LevelLoader;

pub struct LevelGameState {
    pub scene: Scene,
    level_path: PathBuf,
    pub camera_controller: TopDownCameraController,
}

impl LevelGameState {

    pub fn new(level_path: PathBuf) -> Self {
        Self {
            scene: Scene::new(SceneDescription::default(800.0, 600.0)).expect("Failed to create scene"),
            level_path,
            camera_controller: TopDownCameraController,
        }
    }

}

impl GameState for LevelGameState {

    fn on_enter(&mut self, engine: &mut EngineContext) -> Result<(), CoreError> {

        let (width, height) = engine.window_service.framebuffer_size();

        let level_path = self.level_path.to_str().ok_or_else(|| {
            CoreError::GenericError(format!("[Level] chemin de fichier non UTF-8: '{}'", self.level_path.display()))
        })?;

        self.scene = LevelLoader::load_from_file(
            level_path,
            SceneDescription::default(width, height),
            &mut engine.asset_service,
        ).map_err(|e| CoreError::GenericError(e.to_string()))?;

        Ok(())

    }

    fn on_exit(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        Ok(())
    }

    fn input(&mut self, engine: &mut EngineContext, frame: &mut FrameContext) -> Result<(), CoreError> {

        if let Some((width, height)) = engine.input_service.take_screen_size() {
            self.scene.resize(width, height);
        }

        engine.asset_service.update();

        self.camera_controller.on_input(&frame.input, &mut self.scene.camera, &frame.frame_time);

        Ok(())
    }

    fn update(&mut self, engine: &mut EngineContext, _frame: &mut FrameContext, dt: Duration) -> Result<(), CoreError> {
        self.scene.update_animations(&engine.asset_service.cache, dt.as_secs_f32());
        self.scene.update();
        Ok(())
    }

    fn build_views(&mut self, frame: &mut FrameContext) -> Result<(), CoreError> {
        frame.add_scene_view(self.scene.create_view(frame.interpolation_alpha)?);
        Ok(())
    }

    fn execute_commands(&mut self, _engine: &mut EngineContext, frame: &mut FrameContext) -> Result<(), CoreError> {
        SceneCommandExecutor::execute(&mut self.scene, &mut frame.commands.scene_commands);
        Ok(())
    }

}