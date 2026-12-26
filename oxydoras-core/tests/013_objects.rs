//! Exemple : montrer des entités au rendu, et en cacher.
//!
//! La `Scene` remplit la liste d'objets de la `SceneView`. Le `Renderer` ne voit que cette liste, jamais les entités.

use std::sync::LazyLock;
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::asset::{Handle, Meshes};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::game_state::{GameState, GameStateCommands, GameStateManager};
use oxydoras_core::glam::{Mat4, Vec3};
use oxydoras_core::mesh::{Mesh, Shape};
use oxydoras_core::scene::{Appearance, Hidden, ObjectView, Scene, SceneView, Transform};

const RED: Vec3 = Vec3::X;
const BLUE: Vec3 = Vec3::Z;

/// Le handle d'une forme. Aucun `Renderer` ici : personne ne reçoit le mesh.
fn handle(shape: Shape) -> Handle<Mesh> {
    static MESHES: LazyLock<Meshes> = LazyLock::new(|| Meshes::new().0);
    MESHES.shape(shape)
}

fn view_of(scene: &mut Scene) -> SceneView {
    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    view
}

/// Les couleurs à l'écran, triées : l'ordre des objets n'est pas garanti.
fn colors(scene: &mut Scene) -> Vec<[f32; 3]> {
    let mut colors: Vec<_> = view_of(scene).objects.iter().map(|object| object.color.to_array()).collect();
    colors.sort_by(|a, b| a.partial_cmp(b).unwrap());
    colors
}

#[test]
fn shows_the_entities_with_an_appearance() {
    let mut scene = Scene::new();
    let world = scene.world_mut();
    // Un point d'attache : il a une place, mais rien à dessiner.
    let mount = world.spawn(Transform::from_translation(Vec3::X * 2.0)).id();
    world.spawn((Transform::from_translation(Vec3::Y).with_scale(Vec3::splat(3.0)), Appearance::new(handle(Shape::Sphere), RED), ChildOf(mount)));

    let world_from_object = Mat4::from_translation(Vec3::new(2.0, 1.0, 0.0)) * Mat4::from_scale(Vec3::splat(3.0));
    assert_eq!(view_of(&mut scene).objects, [ObjectView { world_from_object, mesh: handle(Shape::Sphere), color: RED }]);
}

#[test]
fn an_appearance_alone_is_at_the_origin() {
    let mut scene = Scene::new();
    scene.world_mut().spawn(Appearance::new(handle(Shape::Cube), RED));
    assert_eq!(view_of(&mut scene).objects, [ObjectView { world_from_object: Mat4::IDENTITY, mesh: handle(Shape::Cube), color: RED }]);
}

#[test]
fn hiding_an_entity_hides_its_descendants() {
    let mut scene = Scene::new();
    let world = scene.world_mut();
    let mech = world.spawn(Appearance::new(handle(Shape::Cube), RED)).id();
    // Entre les deux, un simple groupe, sans place ni apparence.
    let group = world.spawn(ChildOf(mech)).id();
    let turret = world.spawn((Appearance::new(handle(Shape::Cube), BLUE), ChildOf(group))).id();
    assert_eq!(colors(&mut scene), [BLUE.to_array(), RED.to_array()]);

    scene.world_mut().entity_mut(mech).insert(Hidden);
    assert!(colors(&mut scene).is_empty());

    // Montrer le parent ne montre pas un enfant caché pour lui-même.
    scene.world_mut().entity_mut(turret).insert(Hidden);
    scene.world_mut().entity_mut(mech).remove::<Hidden>();
    assert_eq!(colors(&mut scene), [RED.to_array()]);
}

/// Un objet caché avance quand même, et réapparaît à la bonne place.
#[test]
fn a_hidden_entity_keeps_moving() {
    fn drive(mut transforms: Query<&mut Transform>) {
        for mut transform in &mut transforms {
            transform.translation.x += 1.0;
        }
    }
    let mut scene = Scene::new();
    scene.add_systems(drive);
    let mech = scene.world_mut().spawn((Appearance::new(handle(Shape::Cube), RED), Hidden)).id();
    scene.update(Duration::from_millis(10));
    scene.update(Duration::from_millis(10));

    scene.world_mut().entity_mut(mech).remove::<Hidden>();
    assert_eq!(view_of(&mut scene).objects[0].world_from_object, Mat4::from_translation(Vec3::X * 2.0));
}

/// Un état du jeu garde sa scène. S'il en recouvre un autre, les objets des deux sont dans la vue.
#[test]
fn every_visible_state_adds_its_objects() -> Result<(), CoreError> {
    struct Level {
        scene: Scene,
        above: Option<Box<dyn GameState>>,
    }

    impl Level {
        fn new(color: Vec3, above: Option<Box<dyn GameState>>) -> Self {
            let mut scene = Scene::new();
            scene.world_mut().spawn(Appearance::new(handle(Shape::Cube), color));
            Self { scene, above }
        }
    }

    impl GameState for Level {
        fn update(&mut self, step: Duration, commands: &mut GameStateCommands) -> Result<(), GameError> {
            self.scene.update(step);
            if let Some(state) = self.above.take() {
                commands.push(state);
            }
            Ok(())
        }

        fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
            self.scene.build_view(interpolation, view);
            Ok(())
        }
    }

    let mut states = GameStateManager::new(Box::new(Level::new(RED, Some(Box::new(Level::new(BLUE, None))))))?;
    states.update(Duration::from_millis(10))?;
    let colors: Vec<_> = states.build_view(0.5)?.objects.iter().map(|object| object.color).collect();
    assert_eq!(colors, [RED, BLUE]); // l'état du dessous passe en premier
    Ok(())
}
