use std::f32::consts::{FRAC_PI_4, TAU};
use std::time::Duration;

use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, LoadingReport, Material, Texture};
use oxydoras_core::rendering::debug::ValueSender;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Light, Scene, SceneView, Transform};

/// Les tableaux que l'écran de chargement attend.
const FIRST_PAINTINGS: u32 = 12;
/// Le côté de chacun, en pixels. Avec ses mipmaps, il pèse 5,3 Mio : six frames, avec le budget de l'exemple.
const PAINTING_SIZE: u32 = 1024;
const PAINTINGS_PER_ROW: u32 = 6;

/// Un mur de tableaux calculés, tous différents, qui grandit pendant qu'on le regarde.
pub struct Gallery {
    scene: Scene,
    paintings: u32,
    assets: Assets,
    loading: ValueSender<LoadingReport>,
    cameras: Cameras,
    controller: FreeCameraController,
}

/// Des vagues de couleur, réglées par le numéro du tableau.
fn painting(number: u32) -> Texture {
    let seed = number as f32;
    let (across, up, twist) = (2.0 + (seed * 1.7) % 5.0, 1.0 + (seed * 2.3) % 6.0, 1.0 + seed % 3.0);
    Texture::from_fn(PAINTING_SIZE, PAINTING_SIZE, |x, y| {
        let (u, v) = (x as f32 / PAINTING_SIZE as f32 * TAU, y as f32 / PAINTING_SIZE as f32 * TAU);
        let wave = (u * across + (v * twist).sin() * 2.0).sin() + (v * up + (u * twist).cos() * 2.0).sin();
        let channel = |shift: f32| (127.5 + 127.5 * (wave * 1.5 + seed + shift).sin()) as u8;
        [channel(0.0), channel(1.3), channel(2.6), 255]
    })
}

impl Gallery {
    pub fn new(assets: Assets, loading: ValueSender<LoadingReport>) -> Result<Self, CoreError> {
        let mut scene = Scene::new();
        scene.world_mut().spawn((Light::directional(Vec3::ONE, 2.5), Transform::default().with_rotation(Quat::from_rotation_x(-FRAC_PI_4))));

        let mut camera = Camera::new(Vec3::new(-1.6, 1.7, 8.0));
        camera.look_at(Vec3::new(-1.6, 1.7, 0.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        let mut gallery = Self { scene, paintings: 0, assets, loading, cameras, controller };
        for _ in 0..FIRST_PAINTINGS {
            gallery.add_painting()?;
        }
        Ok(gallery)
    }

    /// Calcule un tableau et l'accroche aussitôt. Il apparaîtra tout seul, quand sa texture sera arrivée.
    fn add_painting(&mut self) -> Result<(), CoreError> {
        let texture = self.assets.textures.add(painting(self.paintings))?;
        let material = self.assets.materials.add(Material { roughness: 0.8, ..Material::textured(texture) });
        let (column, row) = (self.paintings % PAINTINGS_PER_ROW, self.paintings / PAINTINGS_PER_ROW);
        let place = Vec3::new((column as f32 - (PAINTINGS_PER_ROW - 1) as f32 / 2.0) * 1.5, row as f32 * 1.5, 0.0);
        let appearance = Appearance::new(self.assets.meshes.shape(Shape::Square), material);
        self.scene.world_mut().spawn((appearance, Transform::from_translation(place).with_scale(Vec3::splat(1.3))));
        self.paintings += 1;
        Ok(())
    }
}

impl GameState for Gallery {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::KeyN) {
            self.add_painting()?;
        }
        self.loading.send(self.assets.loading_report());
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        view.ambient_light = Vec3::splat(0.4);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
