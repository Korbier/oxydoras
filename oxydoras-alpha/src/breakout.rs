use std::time::Duration;

use oxydoras_core::asset::Assets;
use oxydoras_core::error::GameError;
use oxydoras_core::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, Scene, SceneView, Transform};

use crate::ecs::{Paddle, PaddleInput, move_paddle};

/// La distance de la caméra au plan du jeu. À 15 m, on voit environ 17 m de haut et, dans une fenêtre en 16/9, 30 m de large.
const CAMERA_DISTANCE: f32 = 15.0;

/// La partie en cours.
///
/// Le jeu se joue dans le plan Z = 0, face à la caméra : X va vers la droite, Y vers le haut, et le centre de l'écran est à l'origine.
pub struct Breakout {
    scene: Scene,
    cameras: Cameras,
}

impl Breakout {
    pub fn new(assets: Assets) -> Self {

        let mut scene = Scene::new();
        insert_resources(&mut scene);
        insert_systems(&mut scene);
        spawn_paddle(&mut scene, &assets);
       // spawn_witness(&mut scene, &assets);

        // Les systèmes du jeu s'ajoutent ici, avec `scene.add_systems`.


        // Sans rotation, une caméra regarde vers -Z : droit sur le plan du jeu.
        let cameras = Cameras::new(Camera::new(Vec3::Z * CAMERA_DISTANCE));
        Self { scene, cameras }

    }
}

fn insert_resources(scene: &mut Scene) {
    scene.world_mut().insert_resource(PaddleInput(0.0));
}

fn insert_systems(scene: &mut Scene) {
    scene.add_systems(move_paddle);
}


fn spawn_paddle(scene: &mut Scene, assets: &Assets) {

    let paddle = Appearance::new(
        assets.meshes.shape(Shape::Cube),
        assets.materials.color(Vec3::new(1.0, 0.0, 0.0))
    );

    scene.world_mut().spawn((
        Paddle, 
        paddle, 
        Transform::from_translation(Vec3::new(0.0, -7.0, 0.0))
            .with_scale(Vec3::new(3.0,0.5,0.1))
    ));

}

impl GameState for Breakout {
   
    /// Une fois par image : retenir ce que le joueur demande.
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
       
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }

        self.scene.world_mut().resource_mut::<PaddleInput>().0 = 0.0;

        if frame.input.is_key_down(KeyCode::ArrowLeft) {
            self.scene.world_mut().resource_mut::<PaddleInput>().0 = 1.0;
        }

        if frame.input.is_key_down(KeyCode::ArrowRight) {
            self.scene.world_mut().resource_mut::<PaddleInput>().0 = -1.0;
        }

        Ok(())
    }

    /// Soixante fois par seconde, quel que soit l'écran : faire avancer le jeu.
    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    /// Une fois par image : montrer la scène au rendu.
    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
