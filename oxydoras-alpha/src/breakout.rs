use std::time::Duration;

use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::error::GameError;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, Scene, SceneView, Transform};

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
        spawn_witness(&mut scene, &assets);
        // Les systèmes du jeu s'ajoutent ici, avec `scene.add_systems`.

        // Sans rotation, une caméra regarde vers -Z : droit sur le plan du jeu.
        let cameras = Cameras::new(Camera::new(Vec3::Z * CAMERA_DISTANCE));
        Self { scene, cameras }
    }
}

/// Un cube témoin, pour voir que tout marche. À remplacer par la raquette, la balle et les briques.
fn spawn_witness(scene: &mut Scene, assets: &Assets) {
    let cube = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(0.8, 0.25, 0.1)));
    let tilted = Quat::from_rotation_x(0.5) * Quat::from_rotation_y(0.7);
    scene.world_mut().spawn((cube, Transform::default().with_rotation(tilted).with_scale(Vec3::splat(3.0))));
}

impl GameState for Breakout {
    /// Une fois par image : retenir ce que le joueur demande.
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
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
