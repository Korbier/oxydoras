//! Exemple : charger d'abord ce qui presse, et laisser le dessin demander le reste.
//!
//! Le jeu déclare ses ressources et pose ses objets. Ce qui est dessiné est demandé tout seul, du plus proche au plus loin. Le jeu peut imposer une
//! priorité, et demander une pièce entière avant de la montrer.

mod common;
#[path = "common/picture.rs"]
mod picture;
#[path = "common/texture_columns.rs"]
mod texture_columns;

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use std::{fs, thread};

use bevy_ecs::prelude::*;
use oxydoras_core::error::CoreError;
use oxydoras_core::glam::{Mat4, Vec3};
use oxydoras_core::rendering::asset::{AssetState, Assets, Handle, LoadingProgress, Material, Priority, PriorityDistances, Texture};
use oxydoras_core::rendering::mesh::{Mesh, Shape, Vertex};
use oxydoras_core::scene::{Appearance, Hidden, Model, ObjectView, Scene, SceneView, Transform};
use texture_columns::{draw_textured_objects, draw_textured_views};

const GREEN: [u8; 4] = [0, 255, 0, 255];

/// Un seul nœud, avec un triangle et un matériau vert.
const ROBOT: &str = r#"{
    "asset": { "version": "2.0" },
    "buffers": [{ "byteLength": 36, "uri": "data:application/octet-stream;base64,AACAvwAAgL8AAAAAAABAQAAAgL8AAAAAAACAvwAAQEAAAAAA" }],
    "bufferViews": [{ "buffer": 0, "byteLength": 36 }],
    "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [-1, -1, 0], "max": [3, 3, 0] }],
    "materials": [{ "pbrMetallicRoughness": { "baseColorFactor": [0, 1, 0, 1] } }],
    "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 }, "material": 0 }] }],
    "nodes": [{ "name": "body", "mesh": 0 }],
    "scenes": [{ "nodes": [0] }]
}"#;

#[track_caller]
fn wait_until(mut is_done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !is_done() {
        assert!(start.elapsed() < Duration::from_secs(30), "le chargement ne finit pas");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Le thread de chargement est occupé par une première texture, jusqu'à l'ouverture. Ce qui est demandé ensuite attend, et peut changer de place.
struct Blocked {
    assets: Assets,
    open: Sender<()>,
    /// Le nom de chaque ressource, au moment où elle est lue.
    names: Receiver<&'static str>,
    sender: Sender<&'static str>,
}

impl Blocked {
    fn new(assets: &Assets) -> Self {
        let (open, gate) = mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let (started, is_started) = mpsc::channel();
        let first = assets.textures.declare(move || {
            started.send(()).unwrap();
            let _ = gate.lock().unwrap().recv();
            Ok(pixel())
        });
        assets.textures.request(first);
        is_started.recv().unwrap();
        let (sender, names) = mpsc::channel();
        Self { assets: assets.clone(), open, names, sender }
    }

    fn texture(&self, name: &'static str) -> Handle<Texture> {
        let sender = self.sender.clone();
        self.assets.textures.declare(move || {
            sender.send(name).unwrap();
            Ok(pixel())
        })
    }

    fn mesh(&self, name: &'static str) -> Handle<Mesh> {
        let sender = self.sender.clone();
        self.assets.meshes.declare(move || {
            sender.send(name).unwrap();
            Ok(full_screen())
        })
    }

    /// Ouvre, et donne les noms dans l'ordre de lecture.
    #[track_caller]
    fn read<const N: usize>(&self) -> [&'static str; N] {
        self.open.send(()).unwrap();
        std::array::from_fn(|_| self.names.recv_timeout(Duration::from_secs(30)).expect("une lecture manque"))
    }
}

fn pixel() -> Texture {
    Texture::from_fn(1, 1, |_, _| GREEN)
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

fn object(x: f32, mesh: Handle<Mesh>, material: Handle<Material>) -> ObjectView {
    ObjectView::new(Mat4::from_translation(Vec3::X * x), mesh, material)
}

#[test]
fn the_game_imposes_priorities() {
    let (assets, _updates) = Assets::new();
    let blocked = Blocked::new(&assets);
    let [later, forced, ordinary, urgent, raised] = ["later", "forced", "ordinary", "urgent", "raised"].map(|name| blocked.texture(name));
    assets.textures.request_with(later, Priority::Background);
    assets.textures.request_with(forced, Priority::Low);
    assets.textures.request(ordinary);
    assets.textures.request_with(urgent, Priority::Urgent);
    assets.textures.request_with(raised, Priority::Background);
    // Le jeu change d'avis pendant l'attente.
    assets.textures.request_with(raised, Priority::High);

    // Le panneau montre la file telle qu'elle sera lue, après la texture en cours.
    let report = assets.loading_report();
    let mut priorities: Vec<_> = report.assets.iter().filter_map(|asset| asset.priority).collect();
    priorities.dedup();
    assert_eq!(priorities, Priority::ALL);
    assert_eq!(blocked.read(), ["urgent", "raised", "ordinary", "forced", "later"]);
}

/// Le dessin demande ce qui lui manque. Personne d'autre n'appelle `request`.
#[test]
fn drawing_asks_for_the_nearest_first() -> Result<(), CoreError> {
    let picture = draw_textured_objects((4, 4), 64 * 1024, |assets, draw| {
        let blocked = Blocked::new(assets);
        let object = |x, name| object(x, assets.meshes.shape(Shape::Cube), assets.materials.add(Material::textured(blocked.texture(name))));
        let [far, middle, near, shown_later] = [object(500.0, "far"), object(-40.0, "middle"), object(20.0, "near"), object(1.0, "shown later")];
        // Au même endroit que `near`, mais de priorité imposée.
        let last = blocked.texture("last");
        let last_object = ObjectView { material: assets.materials.add(Material::textured(last)), ..near };
        assets.textures.request_with(last, Priority::Background);

        assert_eq!(assets.materials.state(near.material), AssetState::Declared, "personne n'attend encore ses textures");
        draw(&[far, middle, near, last_object])?;
        assert_eq!(assets.materials.state(near.material), AssetState::Queued { size: 0 });
        assert_eq!(assets.materials.state(shown_later.material), AssetState::Declared);

        // Demandé en dernier, mais tout près.
        let mesh = ObjectView { mesh: blocked.mesh("mesh"), ..shown_later };
        let hidden = object(2.0, "never shown");
        draw(&[far, middle, near, last_object, mesh])?;
        assert_eq!(assets.materials.state(hidden.material), AssetState::Declared);

        let order: [_; 6] = blocked.read();
        assert_eq!(order, ["mesh", "shown later", "near", "middle", "far", "last"]);
        let start = Instant::now();
        while !assets.progress().is_complete() && start.elapsed() < Duration::from_secs(30) {
            draw(&[mesh])?;
        }
        assert_eq!(assets.materials.state(mesh.material), AssetState::Ready);
        draw(&[ObjectView { world_from_object: Mat4::IDENTITY, ..mesh }])
    })?;
    if let Some(picture) = picture {
        assert!(picture.iter().all(|pixel| *pixel == GREEN), "{:?}", picture[0]);
    }
    Ok(())
}

/// La caméra bouge pendant l'attente, et les limites se règlent.
#[test]
fn the_order_follows_the_distances() -> Result<(), CoreError> {
    draw_textured_objects((4, 4), 64 * 1024, |assets, draw| {
        let blocked = Blocked::new(assets);
        let [a, b, asked] = ["a", "b", "asked"].map(|name| blocked.texture(name));
        let [material_a, material_b] = [a, b].map(|texture| assets.materials.add(Material::textured(texture)));
        let cube = assets.meshes.shape(Shape::Cube);
        assets.textures.request(asked); // aucun objet : priorité normale
        draw(&[object(5.0, cube, material_a), object(90.0, cube, material_b)])?;
        // Les objets ont bougé : `b` est maintenant le plus proche. `a` sort des distances normales, et passe après `asked`.
        assets.set_priority_distances(PriorityDistances { high: 10.0, normal: 50.0 });
        draw(&[object(90.0, cube, material_a), object(5.0, cube, material_b)])?;
        assert_eq!(blocked.read(), ["b", "asked", "a"]);
        Ok(())
    })?;
    Ok(())
}

/// Une grosse texture de fond est à moitié envoyée quand une texture urgente arrive.
#[test]
fn an_urgent_texture_overtakes_on_the_way_to_the_gpu() -> Result<(), CoreError> {
    draw_textured_objects((4, 4), 64 * 1024, |assets, draw| {
        let large = |assets: &Assets| assets.textures.add(Texture::from_fn(256, 256, |_, _| GREEN));
        let background = large(assets)?;
        assets.textures.request_with(background, Priority::Background);
        draw(&[])?;
        let AssetState::Uploading { sent: before, .. } = assets.textures.state(background) else {
            panic!("elle est en route")
        };

        let urgent = large(assets)?;
        assets.textures.request_with(urgent, Priority::Urgent);
        while assets.textures.state(urgent).is_loading() {
            let AssetState::Uploading { sent, .. } = assets.textures.state(background) else {
                panic!("elle attend son tour")
            };
            assert_eq!(sent, before);
            draw(&[])?;
        }
        while assets.textures.state(background).is_loading() {
            draw(&[])?;
        }
        assert_eq!([background, urgent].map(|texture| assets.textures.state(texture)), [AssetState::Ready; 2]);
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_room_is_ready_before_the_rest() -> Result<(), CoreError> {
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("priorities_robot_{}.gltf", std::process::id()));
    fs::write(&path, ROBOT).unwrap();
    draw_textured_objects((4, 4), 64 * 1024, |assets, draw| {
        let mut scene = Scene::new();
        let blocked = Blocked::new(assets);
        let mut room = |names: [&'static str; 2]| {
            let room = scene.world_mut().spawn((Transform::default(), Hidden)).id();
            let material = assets.materials.add(Material::textured(blocked.texture(names[0])));
            let furniture = scene.world_mut().spawn((Transform::default(), Appearance::new(blocked.mesh(names[1]), material), ChildOf(room))).id();
            (room, furniture)
        };
        let (second, _) = room(["second wall", "second table"]);
        let (first, table) = room(["first wall", "first table"]);
        let robot = Model::declare_file(&path, assets);
        // Deux exemplaires, dont un posé sur la table : un modèle compte une fois.
        for parent in [first, table] {
            let root = robot.spawn(scene.world_mut());
            scene.world_mut().entity_mut(root).insert(ChildOf(parent));
        }
        robot.request_with(Priority::Low);

        let next = scene.request(second, assets, Priority::Background);
        let group = scene.request(first, assets, Priority::Urgent);
        let LoadingProgress { count, remaining, to_read, .. } = group.progress();
        assert_eq!((count, remaining, to_read), (4, 4, 3), "une texture, un mesh, un matériau et un modèle");
        assert_eq!(group.progress().fraction(), 0.0);

        let order: [_; 4] = blocked.read();
        assert!(order[..2].iter().all(|name| name.starts_with("first")) && order[2..].iter().all(|name| name.starts_with("second")), "{order:?}");
        // Le premier groupe finit sans attendre le reste : une ressource jamais dessinée reste en route.
        let endless = Blocked::new(assets);
        let start = Instant::now();
        while !(group.progress().is_complete() && next.progress().is_complete()) && start.elapsed() < Duration::from_secs(30) {
            draw(&[])?;
        }
        assert!(!assets.progress().is_complete());
        // Le modèle a ajouté son mesh et son matériau.
        let LoadingProgress { count, remaining, size, sent, .. } = group.progress();
        assert_eq!((count, remaining), (6, 0));
        assert!(size > 0 && size == sent && group.progress().fraction() == 1.0);

        // Tout est là dès que la porte s'ouvre.
        let mut view = SceneView::default();
        scene.world_mut().entity_mut(first).remove::<Hidden>();
        scene.build_view(1.0, &mut view);
        assert_eq!(view.objects.len(), 3);
        for object in &view.objects {
            assert_eq!((assets.meshes.state(object.mesh), assets.materials.state(object.material)), (AssetState::Ready, AssetState::Ready));
        }
        draw(&view.objects)?;
        drop(endless);
        Ok(())
    })?;
    Ok(())
}

/// Tout ce que contient la scène, quel que soit le parent. Demander deux fois garde la priorité la plus pressée.
#[test]
fn a_whole_scene_can_be_requested() {
    let (assets, _updates) = Assets::new();
    let blocked = Blocked::new(&assets);
    let mut scene = Scene::new();
    let shared = blocked.texture("shared");
    let mut place = |texture, parent: Option<Entity>| {
        let appearance = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.add(Material::textured(texture)));
        let entity = scene.world_mut().spawn((Transform::default(), appearance)).id();
        if let Some(parent) = parent {
            scene.world_mut().entity_mut(entity).insert(ChildOf(parent));
        }
        entity
    };
    let shop = place(shared, None);
    place(blocked.texture("inside"), Some(shop));
    place(blocked.texture("outside"), None);

    let all = scene.request_all(&assets, Priority::Background);
    assert_eq!(all.progress().to_read, 3);
    scene.request(shop, &assets, Priority::High);
    scene.request_all(&assets, Priority::Low);
    assets.textures.request_with(blocked.texture("between"), Priority::Normal);
    let order: [_; 4] = blocked.read();
    assert_eq!(order[2..], ["between", "outside"], "{order:?}");
    wait_until(|| assets.progress().to_read == 0);
}

/// Un modèle posé est lu dès qu'il est dessiné. S'il échoue, le dessin n'insiste pas.
#[test]
fn drawing_asks_for_awaited_models() -> Result<(), CoreError> {
    draw_textured_views((4, 4), 64 * 1024, |assets, draw| {
        let mut scene = Scene::new();
        let robot = Model::declare_file("missing.gltf", assets);
        robot.spawn(scene.world_mut());
        let start = Instant::now();
        while robot.state() != AssetState::Failed && start.elapsed() < Duration::from_secs(30) {
            let mut view = SceneView::default();
            scene.build_view(1.0, &mut view);
            draw(&view)?;
        }
        let mut view = SceneView::default();
        scene.build_view(1.0, &mut view);
        draw(&view)?;
        assert_eq!(robot.state(), AssetState::Failed);
        Ok(())
    })?;
    Ok(())
}

#[test]
fn an_awaited_model_is_in_the_view() {
    let (assets, _updates) = Assets::new();
    let _blocked = Blocked::new(&assets);
    let mut scene = Scene::new();
    let robot = Model::declare_file("robot.gltf", &assets);
    let root = robot.spawn(scene.world_mut());
    scene.world_mut().entity_mut(root).insert(Transform::from_translation(Vec3::Z * 7.0));
    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    assert_eq!(view.awaited_models.iter().map(|awaited| awaited.position).collect::<Vec<_>>(), [Vec3::Z * 7.0]);

    scene.world_mut().entity_mut(root).insert(Hidden);
    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    assert!(view.awaited_models.is_empty());
}
