use bevy_ecs::prelude::Entity;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::GameError;
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, Material};
use oxydoras_core::rendering::debug::ValueSender;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, LoadingGroup, Scene, SceneView, Transform};

use crate::level::Level;
use crate::panels::LevelReport;

const BAR_WIDTH: f32 = 4.0;

/// Une barre qui se remplit. Laisse la place au niveau dès que sa première pièce est complète, sans attendre le reste.
pub struct LoadingScreen {
    scene: Scene,
    bar: Entity,
    first_room: LoadingGroup,
    /// Déjà créé, mais pas encore dessiné : seule sa première pièce est demandée.
    level: Option<Level>,
}

impl LoadingScreen {
    pub fn new(assets: Assets, reports: ValueSender<LevelReport>) -> Self {
        // Elle brille d'elle-même, sans lumière. `shared` : la même à chaque nouveau départ.
        let glow = assets.materials.shared(Material { base_color: Vec3::ZERO, emissive: Vec3::new(0.2, 0.6, 1.0), ..Default::default() });
        let mut scene = Scene::new();
        let bar = scene.world_mut().spawn((Appearance::new(assets.meshes.shape(Shape::Cube), glow), Transform::default().with_scale(Vec3::ZERO))).id();
        let mut level = Level::new(assets, reports);
        Self { scene, bar, first_room: level.request_first_room(), level: Some(level) }
    }
}

impl GameState for LoadingScreen {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
            return Ok(());
        }
        let progress = self.first_room.progress();
        // La barre se remplit depuis la gauche.
        let width = BAR_WIDTH * progress.fraction();
        let bar = Transform::from_translation(Vec3::X * (width - BAR_WIDTH) / 2.0).with_scale(Vec3::new(width, 0.15, 0.15));
        self.scene.world_mut().entity_mut(self.bar).insert(bar);

        if let Some(level) = &self.level {
            level.send_report();
        }
        if progress.is_complete()
            && let Some(level) = self.level.take()
        {
            commands.pop();
            commands.push(Box::new(level));
        }
        Ok(())
    }

    fn build_view(&mut self, _interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = Cameras::new(Camera::new(Vec3::Z * 6.0));
        // Rien ne bouge dans `update` : la barre s'affiche là où elle est.
        self.scene.build_view(1.0, view);
        Ok(())
    }
}
