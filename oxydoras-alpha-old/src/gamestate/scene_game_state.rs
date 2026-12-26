use std::time::Duration;
use std::path::PathBuf;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::engine_context::EngineContext;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_core::game_state::game_state::GameState;
use oxydoras_core::game_state::scene::command::scene_command_executor::SceneCommandExecutor;
use oxydoras_core::game_state::scene::controller::fps_camera_controller::FpsCameraController;
use oxydoras_core::game_state::scene::file::scene_loader::SceneLoader;
use oxydoras_core::game_state::scene::scene::{Scene, SceneDescription};

pub struct MainGameState {
    pub scene: Scene,
    pub camera_controller: FpsCameraController,
    scene_path: PathBuf,
}

impl MainGameState {

    pub fn new(scene_path: PathBuf) -> Self {
        Self {
            scene: Scene::new(SceneDescription::default(800.0, 600.0)).expect("Failed to create scene"),
            camera_controller: FpsCameraController,
            scene_path,
        }
    }

}

impl GameState for MainGameState {

    fn on_enter(&mut self, engine: &mut EngineContext) -> Result<(), CoreError> {

        let (width, height) = engine.window_service.framebuffer_size();
        let scene_path = self.scene_path.to_str().ok_or_else(|| {
            CoreError::GenericError(format!("[Scene] chemin de fichier non UTF-8: '{}'", self.scene_path.display()))
        })?;

        self.scene = SceneLoader::load_from_file(
            scene_path,
            SceneDescription::default(width, height),
            &mut engine.asset_service,
        )?;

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