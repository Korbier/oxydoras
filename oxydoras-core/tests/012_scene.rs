//! Exemple : des entités qui se suivent, comme la tourelle d'un mech.
//!
//! Le jeu ne modifie que des `Transform`, chacun relatif au parent. La `Scene` en déduit où dessiner chaque entité.

use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::glam::{Mat4, Quat, Vec3};
use oxydoras_core::scene::{PreviousTransform, RenderMatrix, Scene, SceneView, SimulationStep, Transform, WorldTransforms};

const STEP: Duration = Duration::from_millis(500);

/// En mètres par seconde.
#[derive(Component)]
struct Velocity(Vec3);

/// En radians par seconde, autour de l'axe vertical.
#[derive(Component)]
struct Spin(f32);

fn drive(step: Res<SimulationStep>, mut moving: Query<(&Velocity, &mut Transform)>) {
    for (velocity, mut transform) in &mut moving {
        transform.translation += velocity.0 * step.0.as_secs_f32();
    }
}

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_translation(Vec3::new(x, y, z))
}

fn position(matrix: Mat4) -> Vec3 {
    matrix.transform_point3(Vec3::ZERO)
}

/// Où l'entité est dessinée.
fn drawn_at(scene: &Scene, entity: Entity) -> Vec3 {
    position(scene.world().get::<RenderMatrix>(entity).expect("l'entité a un Transform").world_from_entity())
}

#[track_caller]
fn assert_near(actual: Vec3, expected: Vec3) {
    assert!(actual.abs_diff_eq(expected, 1e-5), "{actual} au lieu de {expected}");
}

#[test]
fn a_child_follows_its_parent() {
    let mut scene = Scene::new();
    scene.add_systems((drive, spin).chain());

    // Le mech avance d'un mètre par pas. Sa tourelle fait un quart de tour par pas, et le canon dépasse d'un mètre devant elle.
    let mech = scene.world_mut().spawn((at(10.0, 0.0, 0.0), Velocity(Vec3::X * 2.0))).id();
    let turret = scene.world_mut().spawn((at(0.0, 2.0, 0.0), Spin(FRAC_PI_2 * 2.0), ChildOf(mech))).id();
    let cannon = scene.world_mut().spawn((at(0.0, 0.0, -1.0), ChildOf(turret))).id();

    scene.build_view(1.0, &mut SceneView::default());
    assert_near(drawn_at(&scene, cannon), Vec3::new(10.0, 2.0, -1.0));

    scene.update(STEP);
    scene.build_view(1.0, &mut SceneView::default());
    assert_near(drawn_at(&scene, turret), Vec3::new(11.0, 2.0, 0.0));
    assert_near(drawn_at(&scene, cannon), Vec3::new(10.0, 2.0, 0.0)); // tourné vers la gauche, donc vers -X
}

#[test]
fn between_two_steps_a_child_stays_on_its_orbit() {
    let mut scene = Scene::new();
    scene.add_systems(spin);
    let planet = scene.world_mut().spawn((at(0.0, 0.0, 0.0), Spin(FRAC_PI_2 * 2.0))).id();
    let moon = scene.world_mut().spawn((at(1.0, 0.0, 0.0), ChildOf(planet))).id();

    scene.update(STEP);

    // À mi-chemin d'un quart de tour, la lune est à 45°, toujours à un mètre. En ligne droite, elle passerait à 0,7 mètre.
    scene.build_view(0.5, &mut SceneView::default());
    assert_near(drawn_at(&scene, moon), Vec3::new(FRAC_1_SQRT_2, 0.0, -FRAC_1_SQRT_2));

    // La simulation, elle, ne connaît que la fin du pas.
    assert_near(position(scene.world_from_entity(moon).unwrap()), Vec3::NEG_Z);
}

#[test]
fn a_parent_without_transform_only_groups_its_children() {
    let mut scene = Scene::new();
    let group = scene.world_mut().spawn_empty().id();
    let child = scene.world_mut().spawn((at(1.0, 2.0, 3.0), ChildOf(group))).id();

    scene.build_view(1.0, &mut SceneView::default());
    assert_near(drawn_at(&scene, child), Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(scene.world_from_entity(group), None);
}

#[test]
fn despawning_a_parent_despawns_its_children() {
    let mut scene = Scene::new();
    let mech = scene.world_mut().spawn(Transform::default()).id();
    let turret = scene.world_mut().spawn((Transform::default(), ChildOf(mech))).id();
    let cannon = scene.world_mut().spawn((Transform::default(), ChildOf(turret))).id();

    scene.world_mut().despawn(mech);
    assert!(scene.world().get_entity(cannon).is_err());
}

#[test]
fn a_new_or_teleported_entity_does_not_slide() {
    let mut scene = Scene::new();
    let entity = scene.world_mut().spawn(at(5.0, 0.0, 0.0)).id();
    scene.build_view(0.0, &mut SceneView::default());
    assert_near(drawn_at(&scene, entity), Vec3::X * 5.0);

    fn teleport(mut entities: Query<(&mut Transform, &mut PreviousTransform)>) {
        for (mut transform, mut previous) in &mut entities {
            transform.translation = Vec3::X * 100.0;
            previous.forget();
        }
    }
    scene.add_systems(teleport);
    scene.update(STEP);
    scene.build_view(0.0, &mut SceneView::default());
    assert_near(drawn_at(&scene, entity), Vec3::X * 100.0);
}

/// La place d'avant était relative à l'ancien parent : l'interpoler avec la nouvelle n'aurait pas de sens.
#[test]
fn changing_parent_does_not_slide() {
    #[derive(Resource)]
    struct Grab {
        hand: Entity,
        object: Entity,
    }
    fn grab(grab: Res<Grab>, mut commands: Commands) {
        commands.entity(grab.object).insert((Transform::default(), ChildOf(grab.hand)));
    }
    fn release(grab: Res<Grab>, mut commands: Commands) {
        commands.entity(grab.object).insert(at(3.0, 0.0, 0.0)).remove::<ChildOf>();
    }

    for (starts_held, expected) in [(false, Vec3::X * 50.0), (true, Vec3::X * 3.0)] {
        let mut scene = Scene::new();
        let hand = scene.world_mut().spawn(at(50.0, 0.0, 0.0)).id();
        let object = scene.world_mut().spawn(at(1.0, 0.0, 0.0)).id();
        scene.world_mut().insert_resource(Grab { hand, object });
        if starts_held {
            scene.world_mut().entity_mut(object).insert(ChildOf(hand));
            scene.add_systems(release);
        } else {
            scene.add_systems(grab);
        }
        scene.update(STEP);
        scene.build_view(0.0, &mut SceneView::default());
        assert_near(drawn_at(&scene, object), expected);
    }
}

/// Dans un système, `WorldTransforms` donne la place exacte, quelle que soit la dernière frame dessinée.
#[test]
fn a_system_can_ask_where_an_entity_is() {
    #[derive(Component)]
    struct Cannon;
    #[derive(Component)]
    struct Shell;

    fn fire(cannons: Query<Entity, With<Cannon>>, transforms: WorldTransforms, mut commands: Commands) {
        for cannon in &cannons {
            let world_from_cannon = transforms.world_from_entity(cannon).expect("le canon a un Transform");
            commands.spawn((Transform::from_translation(position(world_from_cannon)), Shell));
        }
    }

    let mut scene = Scene::new();
    scene.add_systems((drive, fire).chain());
    let mech = scene.world_mut().spawn((at(10.0, 0.0, 0.0), Velocity(Vec3::X * 2.0))).id();
    scene.world_mut().spawn((at(0.0, 2.0, -1.0), Cannon, ChildOf(mech)));

    scene.update(STEP);
    let shell = scene.world_mut().query_filtered::<&Transform, With<Shell>>().single(scene.world()).unwrap().translation;
    assert_near(shell, Vec3::new(11.0, 2.0, -1.0));
}

/// Une boucle de parents ferait tourner le moteur sans fin : le dernier lien est refusé, avec un message dans les journaux.
#[test]
fn an_entity_cannot_be_its_own_ancestor() {
    let mut scene = Scene::new();
    let world = scene.world_mut();
    let grandparent = world.spawn(at(1.0, 0.0, 0.0)).id();
    let parent = world.spawn((at(1.0, 0.0, 0.0), ChildOf(grandparent))).id();
    let child = world.spawn((at(1.0, 0.0, 0.0), ChildOf(parent))).id();

    world.entity_mut(grandparent).insert(ChildOf(child));
    assert!(world.get::<ChildOf>(grandparent).is_none());

    scene.build_view(1.0, &mut SceneView::default());
    assert_near(drawn_at(&scene, child), Vec3::X * 3.0);

    // Plusieurs liens d'un seul coup, dont deux qui se mordent la queue : il ne reste pas de boucle.
    let world = scene.world_mut();
    let [a, b, c] = [(); 3].map(|_| world.spawn(at(1.0, 0.0, 0.0)).id());
    world.insert_batch([(c, ChildOf(a)), (a, ChildOf(b)), (b, ChildOf(a))]);
    assert!(scene.world_from_entity(c).is_some());
    assert!([a, b].iter().any(|&entity| scene.world().get::<ChildOf>(entity).is_none()));
}

/// Des milliers de petites rotations ne déforment pas l'objet.
#[test]
fn rotating_for_a_long_time_keeps_the_size() {
    let mut transform = Transform::default();
    for _ in 0..1_000_000 {
        transform.rotate(Quat::from_euler(oxydoras_core::glam::EulerRot::XYZ, 0.011, 0.007, 0.013));
    }
    let edge = transform.matrix().transform_vector3(Vec3::X).length();
    assert!((edge - 1.0).abs() < 1e-5, "{edge}");
}
