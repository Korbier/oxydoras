//! Exemple : décrire une scène dans un fichier TOML, et comprendre un fichier refusé.

use std::fs;
use std::path::PathBuf;

use bevy_ecs::prelude::*;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::error::{CoreError, ErrorReport};
use oxydoras_core::glam::{Mat4, Vec3};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Hidden, Projection, Scene, SceneFile, SceneProblem, SceneView};

/// `name` est propre à chaque test : ils tournent en même temps.
fn load_text(name: &str, content: &str) -> Result<SceneFile, CoreError> {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, content).unwrap();
    SceneFile::load(&path)
}

#[track_caller]
fn problem(name: &str, content: &str) -> SceneProblem {
    match load_text(name, content) {
        Err(CoreError::SceneInvalidContent { cause, .. }) => cause,
        other => panic!("un fichier refusé était attendu : {other:?}"),
    }
}

#[track_caller]
fn assert_near(actual: Vec3, expected: Vec3) {
    assert!(actual.abs_diff_eq(expected, 1e-5), "{actual} au lieu de {expected}");
}

const MECH: &str = r#"
# L'enfant peut venir avant son parent.
[[entities]]
name = "cannon"
parent = "turret"
translation = [0, 0, -1]
shape = "cube"
color = [1, 0, 0]

[[entities]]
name = "turret"
parent = "mech"
translation = [0, 2, 0]
rotation = [0, 90, 0] # un quart de tour vers la gauche

[[entities]]
name = "mech"
translation = [10, 0, 0]

[[entities]]
shape = "sphere"
hidden = true
"#;

#[test]
fn creates_entities_that_follow_each_other() -> Result<(), CoreError> {
    let mut scene = Scene::new();
    let (assets, _updates) = Assets::new();
    let mech = load_text("mech.toml", MECH)?.spawn(scene.world_mut(), &assets);

    let cannon = mech.entity("cannon")?;
    assert_near(scene.world_from_entity(cannon).unwrap().transform_point3(Vec3::ZERO), Vec3::new(9.0, 2.0, 0.0));
    assert_eq!(scene.world().get::<Appearance>(cannon), Some(&Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::X))));
    assert_eq!(scene.world().get::<ChildOf>(cannon), Some(&ChildOf(mech.entity("turret")?)));
    assert_eq!(scene.world().get::<Name>(cannon).map(Name::as_str), Some("cannon")); // pour un futur inspecteur

    // La sphère, sans nom ni couleur : blanche, à l'origine et cachée.
    let sphere = scene.world_mut().query_filtered::<&Appearance, With<Hidden>>().single(scene.world()).unwrap();
    assert_eq!(*sphere, Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::ONE)));

    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    assert_eq!(view.objects.len(), 1, "seul le canon est visible");
    Ok(())
}

/// Un niveau part d'un seul coup, sans toucher au reste. Le même fichier peut servir plusieurs fois.
#[test]
fn despawning_the_root_removes_the_whole_file() -> Result<(), CoreError> {
    let mut scene = Scene::new();
    let file = load_text("twice.toml", MECH)?;
    let (first, second) = (file.spawn(scene.world_mut(), &Assets::new().0), file.spawn(scene.world_mut(), &Assets::new().0));
    assert_ne!(first.entity("mech")?, second.entity("mech")?);

    let count = |scene: &mut Scene| scene.world_mut().query::<&oxydoras_core::scene::Transform>().iter(scene.world()).count();
    assert_eq!(count(&mut scene), 8);
    scene.world_mut().despawn(first.root());
    assert_eq!(count(&mut scene), 4);
    assert!(scene.world().get_entity(second.entity("cannon")?).is_ok());
    Ok(())
}

#[test]
fn reads_the_camera() -> Result<(), CoreError> {
    let camera = load_text("camera.toml", "[camera]\nposition = [0, 0, 5]\ntarget = [5, 0, 5]\nvertical_fov = 90\n")?.camera().unwrap();
    assert_eq!(camera.position, Vec3::Z * 5.0);
    assert_near(camera.forward(), Vec3::X);
    assert_eq!(camera.projection, Projection { vertical_fov: 90_f32.to_radians(), ..Default::default() });
    Ok(())
}

/// Les trois angles s'appliquent l'un après l'autre, autour des axes de l'entité, comme dans l'ancien moteur.
#[test]
fn rotates_around_x_then_y_then_z() -> Result<(), CoreError> {
    let mut scene = Scene::new();
    let spawned = load_text("rotation.toml", "[[entities]]\nname = \"a\"\nrotation = [90, 90, 90]\n")?.spawn(scene.world_mut(), &Assets::new().0);
    let quarter = 90_f32.to_radians();
    let expected = Mat4::from_rotation_x(quarter) * Mat4::from_rotation_y(quarter) * Mat4::from_rotation_z(quarter);
    let actual = scene.world_from_entity(spawned.entity("a")?).unwrap();
    assert!(actual.abs_diff_eq(expected, 1e-5), "{actual}");
    Ok(())
}

#[test]
fn accepts_an_empty_file() -> Result<(), CoreError> {
    let file = load_text("empty_scene.toml", "")?;
    assert!(file.camera().is_none());
    Ok(())
}

#[test]
fn explains_what_is_wrong() {
    let cases = [
        ("duplicate", "[[entities]]\nname = \"a\"\n[[entities]]\nname = \"a\"", "deux entités s'appellent « a »"),
        ("parent", "[[entities]]\nname = \"a\"\nparent = \"b\"", "entité « a » : son parent « b » n'existe pas"),
        ("self", "[[entities]]\nname = \"a\"\nparent = \"a\"", "entité « a » descend d'elle-même : ses parents forment une boucle"),
        ("color", "[[entities]]\n[[entities]]\nshape = \"cube\"\ncolor = [255, 0, 0]", "entité n° 2 du fichier, color : chaque valeur va de 0 à 1, et non de 0 à 255"),
        ("no_shape", "[[entities]]\nname = \"a\"\ncolor = [1, 0, 0]", "entité « a », color : ne sert à rien sans shape"),
        ("nan", "[[entities]]\nname = \"a\"\nscale = [1, nan, 1]", "entité « a », scale : doit être faite de vrais nombres"),
        ("target", "[camera]\nposition = [1, 1, 1]\ntarget = [1, 1, 1]", "caméra, target : doit être ailleurs que la caméra"),
        ("fov", "[camera]\nposition = [1, 1, 1]\ntarget = [0, 0, 0]\nvertical_fov = 180", "caméra, vertical_fov : doit être entre 0 et 180 degrés"),
        ("far", "[camera]\nposition = [1, 1, 1]\ntarget = [0, 0, 0]\nfar = 0.05", "caméra, far : doit être plus grand que near"),
    ];
    for (name, content, expected) in cases {
        assert_eq!(problem(&format!("wrong_{name}.toml"), content).to_string(), expected);
    }
}

/// Une boucle est trouvée même si l'on y arrive par une entité qui n'en fait pas partie.
#[test]
fn finds_a_loop_of_parents() {
    let entity = |name, parent| format!("[[entities]]\nname = \"{name}\"\nparent = \"{parent}\"\n");
    let content = entity("outside", "a") + &entity("a", "b") + &entity("b", "c") + &entity("c", "a");
    assert_eq!(problem("loop.toml", &content), SceneProblem::ParentLoop { entity: "entité « a »".to_string() });
}

#[test]
fn shows_where_a_misspelled_name_is() {
    let report = ErrorReport::from(load_text("misspelled.toml", "[[entities]]\nname = \"a\"\ntranslate = [1, 0, 0]\n").unwrap_err()).to_string();
    println!("{report}"); // visible avec --nocapture
    assert!(report.contains("misspelled.toml") && report.contains("line 3") && report.contains("translate"), "{report}");

    let report = ErrorReport::from(load_text("shape.toml", "[[entities]]\nshape = \"cone\"\n").unwrap_err()).to_string();
    assert!(report.contains("cone") && report.contains("sphere"), "{report}");
}

#[test]
fn reports_what_is_missing() -> Result<(), CoreError> {
    assert!(matches!(SceneFile::load("missing.toml"), Err(CoreError::SceneFileError { .. })));

    let spawned = load_text("nobody.toml", "")?.spawn(Scene::new().world_mut(), &Assets::new().0);
    assert!(matches!(spawned.entity("turret"), Err(CoreError::SceneUnknownEntity { name }) if name == "turret"));
    Ok(())
}
