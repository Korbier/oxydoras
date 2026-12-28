use bevy_ecs::prelude::Entity;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, LoadingReport, Material};
use oxydoras_core::rendering::debug::ValueSender;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, Scene, SceneView, Transform};

use crate::gallery::Gallery;

const BAR_WIDTH: f32 = 4.0;

/// Une barre qui se remplit. Laisse la place à la galerie dès que tout est sur le GPU.
pub struct LoadingScreen {
    scene: Scene,
    bar: Entity,
    assets: Assets,
    loading: ValueSender<LoadingReport>,
    /// Déjà créée : ses ressources sont en route.
    gallery: Option<Gallery>,
}

impl LoadingScreen {
    pub fn new(assets: Assets, loading: ValueSender<LoadingReport>) -> Result<Self, CoreError> {
        // La barre d'abord : elle doit arriver avant ce qu'elle fait attendre. Elle brille d'elle-même, sans lumière.
        let glow = assets.materials.add(Material { base_color: Vec3::ZERO, emissive: Vec3::new(0.2, 0.6, 1.0), ..Default::default() });
        let mut scene = Scene::new();
        let bar = scene.world_mut().spawn((Appearance::new(assets.meshes.shape(Shape::Cube), glow), Transform::default().with_scale(Vec3::ZERO))).id();
        let gallery = Some(Gallery::new(assets.clone(), loading.clone())?);
        Ok(Self { scene, bar, assets, loading, gallery })
    }
}

impl GameState for LoadingScreen {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
            return Ok(());
        }
        self.loading.send(self.assets.loading_report());

        let progress = self.assets.progress();
        if progress.is_complete()
            && let Some(gallery) = self.gallery.take()
        {
            commands.pop();
            commands.push(Box::new(gallery));
        }
        // La barre se remplit depuis la gauche.
        let width = BAR_WIDTH * progress.fraction();
        let bar = Transform::from_translation(Vec3::X * (width - BAR_WIDTH) / 2.0).with_scale(Vec3::new(width, 0.15, 0.15));
        self.scene.world_mut().entity_mut(self.bar).insert(bar);
        Ok(())
    }

    fn build_view(&mut self, _interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = Cameras::new(Camera::new(Vec3::Z * 6.0));
        // Rien ne bouge dans `update` : la barre s'affiche là où elle est.
        self.scene.build_view(1.0, view);
        Ok(())
    }
}
