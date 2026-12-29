//! Exemple : lire des fichiers et calculer des ressources pendant que le jeu continue.
//!
//! Une ressource déclarée n'est qu'un handle et une recette. Une fois demandée, un thread de chargement la prépare, puis elle part vers le GPU comme
//! les autres. Un échec ne concerne qu'elle.

mod common;
#[path = "common/picture.rs"]
mod picture;
#[path = "common/texture_columns.rs"]
mod texture_columns;

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use bevy_ecs::prelude::*;
use image::{Rgb, RgbImage};
use oxydoras_core::error::CoreError;
use oxydoras_core::glam::{Mat4, Vec3};
use oxydoras_core::rendering::asset::{AssetState, AssetUpdates, Assets, Material, Texture, TextureKind};
use oxydoras_core::rendering::mesh::{Mesh, Vertex};
use oxydoras_core::scene::{Appearance, Model, ObjectView, Scene, SceneView, SpawnedScene, Transform};
use texture_columns::draw_textured_objects;

/// Un corps sans mesh, et une main deux mètres plus haut, faite d'un triangle.
const ROBOT: &str = r#"{
    "asset": { "version": "2.0" },
    "buffers": [{ "byteLength": 36, "uri": "data:application/octet-stream;base64,AACAvwAAgL8AAAAAAABAQAAAgL8AAAAAAACAvwAAQEAAAAAA" }],
    "bufferViews": [{ "buffer": 0, "byteLength": 36 }],
    "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [-1, -1, 0], "max": [3, 3, 0] }],
    "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
    "nodes": [{ "name": "body", "children": [1] }, { "name": "hand", "mesh": 0, "translation": [0, 2, 0] }],
    "scenes": [{ "nodes": [0] }]
}"#;

/// Un dossier vide, propre à chaque test : ils tournent en même temps.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("loading_thread").join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Joue des frames jusqu'à ce que `is_done` soit vrai.
#[track_caller]
fn play_until(mut is_done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !is_done() {
        assert!(start.elapsed() < Duration::from_secs(30), "le chargement ne finit pas");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Une porte que le test ouvre quand il veut, pour qu'une lecture dure le temps voulu.
fn gate() -> (Sender<()>, Mutex<Receiver<()>>) {
    let (open, gate) = mpsc::channel();
    (open, Mutex::new(gate))
}

fn pixel(color: [u8; 4]) -> Texture {
    Texture::from_fn(1, 1, |_, _| color)
}

#[test]
fn the_game_goes_on_during_a_reading() {
    let (assets, _updates) = Assets::new();
    let (open, gate) = gate();
    let slow = assets.textures.declare(move || {
        gate.lock().unwrap().recv().unwrap();
        Ok(Texture::from_fn(4, 4, |_, _| [255; 4]))
    });
    let next = assets.meshes.declare(|| Ok(Mesh::sphere(8)));
    assert_eq!(assets.textures.state(slow), AssetState::Declared);
    assert!(assets.progress().is_complete(), "rien n'est demandé");

    // `request` n'attend pas, et la redemander ne la lit pas deux fois.
    assets.textures.request(slow);
    assets.textures.request(slow);
    assets.meshes.request(next);
    assert_eq!((assets.textures.state(slow), assets.meshes.state(next)), (AssetState::Reading, AssetState::Reading));
    let progress = assets.progress();
    assert_eq!((progress.count, progress.to_read, progress.fraction()), (2, 2, 0.0));
    let report = assets.loading_report();
    assert_eq!(report.assets.iter().map(|asset| (asset.name.as_str(), asset.state)).collect::<Vec<_>>(), [("Texture#0", AssetState::Reading), ("Mesh#0", AssetState::Reading)]);

    open.send(()).unwrap();
    play_until(|| assets.progress().to_read == 0);
    // 4 × 4, 2 × 2 et 1 × 1 pixels : les mipmaps sont calculées dans l'autre thread aussi.
    assert_eq!(assets.textures.state(slow), AssetState::Queued { size: (16 + 4 + 1) * 4 });
    assert!(matches!(assets.meshes.state(next), AssetState::Queued { size: 1.. }));
}

#[test]
fn a_failure_concerns_one_asset() {
    let folder = folder("failure");
    fs::write(folder.join("broken.png"), "ceci n'est pas une image").unwrap();
    let (assets, _updates) = Assets::new();
    let missing = assets.textures.declare_file(folder.join("missing.png"), TextureKind::Color);
    let broken = assets.textures.declare_file(folder.join("broken.png"), TextureKind::Color);
    let too_large = assets.textures.declare(|| Ok(Texture { width: 5000, ..pixel([0; 4]) }));
    let panicking = assets.meshes.declare(|| panic!("une faute dans la recette"));
    let good = assets.textures.declare(|| Ok(pixel([255; 4])));
    for texture in [missing, broken, too_large] {
        assets.textures.request(texture);
    }
    assets.meshes.request(panicking);
    assets.textures.request(good);

    play_until(|| !matches!(assets.textures.state(good), AssetState::Reading));
    assert!([missing, broken, too_large].iter().all(|texture| assets.textures.state(*texture) == AssetState::Failed));
    assert_eq!(assets.meshes.state(panicking), AssetState::Failed);
    assert_eq!(assets.textures.state(good), AssetState::Queued { size: 4 }, "le thread continue après une panique");
    assert_eq!(assets.progress().remaining, 1, "un écran de chargement n'attend pas les échecs");

    assert!(matches!(Texture::load(folder.join("missing.png"), TextureKind::Color), Err(CoreError::TextureFileError { .. })));
    assert!(matches!(Texture::load(folder.join("broken.png"), TextureKind::Color), Err(CoreError::TextureInvalidImage { .. })));
}

#[test]
fn a_model_is_placed_before_being_read() -> Result<(), CoreError> {
    let folder = folder("model");
    fs::write(folder.join("robot.gltf"), ROBOT).unwrap();
    let (assets, _updates) = Assets::new();
    let mut scene = Scene::new();

    // Le thread est occupé : le modèle ne peut pas être lu tout de suite.
    let (open, gate) = gate();
    assets.meshes.request(assets.meshes.declare(move || {
        gate.lock().unwrap().recv().unwrap();
        Ok(Mesh::cube())
    }));
    let robot = Model::declare_file(folder.join("robot.gltf"), &assets);
    assert_eq!(robot.state(), AssetState::Declared);
    let root = robot.spawn(scene.world_mut());
    assert_eq!(robot.state(), AssetState::Declared, "il n'est pas encore dessiné");
    robot.request();
    assert!(assets.loading_report().assets.iter().any(|asset| asset.name.ends_with("robot.gltf")));

    // Le jeu s'en sert déjà.
    scene.world_mut().entity_mut(root).insert(Transform::from_translation(Vec3::X));
    scene.update(Duration::from_millis(16));
    let destroyed = robot.spawn(scene.world_mut());
    scene.world_mut().despawn(destroyed);
    assert_eq!(scene.world().get::<Name>(root).map(Name::as_str), Some("robot"));
    assert!(scene.world().get::<Children>(root).is_none() && scene.world().get::<SpawnedScene>(root).is_none());

    // Il est complété à l'arrivée, là où est sa racine.
    open.send(()).unwrap();
    play_until(|| robot.state() == AssetState::Ready);
    scene.update(Duration::from_millis(16));
    let hand = scene.world().get::<SpawnedScene>(root).expect("ses entités sont créées").entity("hand")?;
    assert_eq!(scene.world_from_entity(hand), Some(Mat4::from_translation(Vec3::new(1.0, 2.0, 0.0))));

    // Le suivant est complet tout de suite, et partage les ressources.
    let second = robot.spawn(scene.world_mut());
    let second_hand = scene.world().get::<SpawnedScene>(second).unwrap().entity("hand")?;
    assert_eq!(scene.world().get::<Appearance>(second_hand), scene.world().get::<Appearance>(hand));
    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    assert_eq!(view.objects.len(), 2);
    Ok(())
}

#[test]
fn a_model_can_fail_then_succeed() {
    let path = folder("retry").join("robot.gltf");
    let (assets, _updates) = Assets::new();
    let mut scene = Scene::new();
    let robot = Model::declare_file(&path, &assets);
    let root = robot.spawn(scene.world_mut());
    robot.request();
    play_until(|| robot.state() == AssetState::Failed);
    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    assert!(view.objects.is_empty() && scene.world().get::<Transform>(root).is_some());

    // Le fichier est réparé pendant que le jeu tourne. L'exemplaire déjà posé en profite, même en pause.
    fs::write(&path, ROBOT).unwrap();
    robot.request();
    play_until(|| robot.state() == AssetState::Ready);
    scene.build_view(1.0, &mut view);
    assert_eq!(view.objects.len(), 1);
}

#[test]
fn what_is_removed_does_not_come_back() {
    let path = folder("removed").join("robot.gltf");
    fs::write(&path, ROBOT).unwrap();
    let (assets, _updates) = Assets::new();
    let mut scene = Scene::new();
    let (open, gate) = gate();
    let (started, is_started) = mpsc::channel();
    let texture = assets.textures.declare(move || {
        started.send(()).unwrap();
        gate.lock().unwrap().recv().unwrap();
        Ok(pixel([255; 4]))
    });
    let robot = Model::declare_file(&path, &assets);
    assets.textures.request(texture);
    robot.spawn(scene.world_mut());
    robot.request();

    // La texture est en cours de calcul, et le modèle attend son tour.
    is_started.recv().unwrap();
    assets.textures.remove(texture);
    robot.clone().remove();
    assert!(assets.progress().is_complete());
    open.send(()).unwrap();
    // Le thread prend les demandes dans l'ordre : celle-ci passe après les deux autres.
    let last = assets.meshes.declare(|| Ok(Mesh::cube()));
    assets.meshes.request(last);
    play_until(|| assets.meshes.state(last) != AssetState::Reading);
    assert_eq!((assets.textures.state(texture), robot.state()), (AssetState::Removed, AssetState::Removed));
    assert_eq!(assets.progress().count, 1, "rien d'autre n'est parti vers le GPU");
    assets.textures.request(texture);
    assert_eq!(assets.textures.state(texture), AssetState::Removed);
}

/// Le modèle est enlevé avant, pendant ou après sa lecture, selon les tours : dans tous les cas, ses ressources partent avec lui.
#[test]
fn a_model_removed_at_any_time_leaves_nothing() {
    let path = folder("removed_any_time").join("robot.gltf");
    fs::write(&path, ROBOT).unwrap();
    for turn in 0..100 {
        let (assets, _updates) = Assets::new();
        let robot = Model::declare_file(&path, &assets);
        robot.request();
        thread::sleep(Duration::from_micros(turn * 10));
        robot.remove();
        let last = assets.meshes.declare(|| Ok(Mesh::cube()));
        assets.meshes.request(last);
        play_until(|| assets.meshes.state(last) != AssetState::Reading);
        let progress = assets.progress();
        assert_eq!((progress.count, progress.remaining, progress.to_read), (1, 1, 0), "tour {turn}");
    }
}

/// Le jeu se ferme pendant un chargement : personne n'attend le thread, qui s'arrête sans lire la suite.
#[test]
fn the_game_can_leave_during_a_reading() {
    let (assets, updates) = Assets::new();
    let (open, gate) = gate();
    let (sender, receiver) = mpsc::channel();
    let started = sender.clone();
    let slow = assets.textures.declare(move || {
        started.send("slow").unwrap();
        gate.lock().unwrap().recv().unwrap();
        Ok(pixel([255; 4]))
    });
    let next = assets.textures.declare(move || {
        sender.send("next").unwrap();
        Ok(pixel([255; 4]))
    });
    assets.textures.request(slow);
    assets.textures.request(next);
    assert_eq!(receiver.recv(), Ok("slow"));
    drop::<(Assets, AssetUpdates)>((assets, updates));
    open.send(()).unwrap();
    assert!(receiver.recv().is_err(), "la seconde n'est jamais lue");
}

/// Couvre toute l'image, vu des deux côtés.
fn full_screen() -> Mesh {
    let corner = |x: f32, y: f32| Vertex { position: Vec3::new(x, y, 0.0), normal: Vec3::Z, tangent: Vec3::X.extend(1.0), ..Default::default() };
    Mesh {
        vertices: vec![corner(-1.0, -1.0), corner(3.0, -1.0), corner(-1.0, 3.0)],
        indices: vec![0, 1, 2, 0, 2, 1],
        ..Default::default()
    }
}

#[test]
fn an_unreadable_texture_is_magenta_until_it_is_repaired() -> Result<(), CoreError> {
    let path = folder("picture").join("green.png");
    let picture = |is_repaired: bool| {
        let path = path.clone();
        draw_textured_objects((4, 4), 64 * 1024, move |assets, draw| {
            let _ = fs::remove_file(&path);
            let texture = assets.textures.declare_file(&path, TextureKind::Color);
            let material = assets.materials.add(Material::textured(texture));
            let mesh = assets.meshes.declare(|| Ok(full_screen()));
            // Un mesh qui échoue ne montre rien, et n'empêche pas les autres d'être dessinés.
            let failing = assets.meshes.declare(|| Err(CoreError::MeshInvalid { reason: "pour le test".to_string() }));
            assets.textures.request(texture);
            assets.meshes.request(mesh);
            assets.meshes.request(failing);
            let objects = [failing, mesh].map(|mesh| ObjectView::new(Mat4::IDENTITY, mesh, material));
            let start = Instant::now();
            while !assets.progress().is_complete() && start.elapsed() < Duration::from_secs(30) {
                draw(&objects)?;
            }
            assert_eq!((assets.textures.state(texture), assets.meshes.state(mesh), assets.materials.state(material)), (AssetState::Failed, AssetState::Ready, AssetState::Ready));

            if is_repaired {
                RgbImage::from_pixel(2, 2, Rgb([0, 255, 0])).save(&path).unwrap();
                assets.textures.request(texture);
                while assets.textures.state(texture).is_loading() && start.elapsed() < Duration::from_secs(30) {
                    draw(&objects)?;
                }
                assert_eq!(assets.textures.state(texture), AssetState::Ready);
            }
            draw(&objects)
        })
    };
    for (is_repaired, color) in [(false, [255, 0, 255, 255]), (true, [0, 255, 0, 255])] {
        let Some(pixels) = picture(is_repaired)? else { return Ok(()) };
        assert!(pixels.iter().all(|pixel| *pixel == color), "réparée : {is_repaired}, {:?}", pixels[0]);
    }
    Ok(())
}
