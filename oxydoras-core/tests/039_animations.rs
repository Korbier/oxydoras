//! Exemple : jouer les animations d'un modèle glTF, en changer, et laisser le jeu corriger un nœud.
//!
//! Le modèle est écrit par le test : un bras, qui porte une main. Il n'a pas de mesh, car une animation ne fait que déplacer des nœuds. Aucun GPU
//! n'est donc nécessaire.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::error::CoreError;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::rendering::asset::{AssetState, AssetUpdates, Assets};
use oxydoras_core::scene::{Animation, AnimationPlayer, Model, ModelFile, ModelProblem, RenderMatrix, Scene, SceneView, SpawnedScene, Transform};

/// Les clés d'une propriété d'un nœud. glTF range à part les instants et les valeurs.
struct Track<'a> {
    node: usize,
    /// `translation`, `rotation` ou `scale`.
    property: &'a str,
    /// `STEP`, `LINEAR` ou `CUBICSPLINE`.
    interpolation: &'a str,
    times: &'a [f32],
    values: Vec<f32>,
}

const ARM: usize = 0;
const HAND: usize = 1;

/// Écrit un `.gltf` et ses données dans un dossier propre à chaque test : ils tournent en même temps.
fn write(folder: &str, animations: &[(&str, Vec<Track>)]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("animations").join(folder);
    fs::create_dir_all(&folder).unwrap();
    let (mut data, mut views, mut accessors, mut written) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut accessor = |numbers: &[f32], kind: &str, size: usize| {
        views.push(format!(r#"{{ "buffer": 0, "byteOffset": {}, "byteLength": {} }}"#, data.len(), size_of_val(numbers)));
        data.extend(numbers.iter().copied().flat_map(f32::to_le_bytes));
        accessors.push(format!(r#"{{ "bufferView": {}, "componentType": 5126, "count": {}, "type": "{kind}" }}"#, views.len() - 1, numbers.len() / size));
        views.len() - 1
    };
    for (name, tracks) in animations {
        let (mut samplers, mut channels) = (Vec::new(), Vec::new());
        for Track { node, property, interpolation, times, values } in tracks {
            let input = accessor(times, "SCALAR", 1);
            let output = if *property == "rotation" { accessor(values, "VEC4", 4) } else { accessor(values, "VEC3", 3) };
            samplers.push(format!(r#"{{ "input": {input}, "output": {output}, "interpolation": "{interpolation}" }}"#));
            channels.push(format!(r#"{{ "sampler": {}, "target": {{ "node": {node}, "path": "{property}" }} }}"#, samplers.len() - 1));
        }
        let name = if name.is_empty() { String::new() } else { format!(r#""name": "{name}", "#) };
        written.push(format!(r#"{{ {name}"samplers": [{}], "channels": [{}] }}"#, samplers.join(","), channels.join(",")));
    }

    let json = format!(
        r#"{{
        "asset": {{ "version": "2.0" }},
        "scenes": [{{ "nodes": [0] }}],
        "nodes": [{{ "name": "arm", "translation": [0, 1, 0], "children": [1] }}, {{ "name": "hand", "translation": [2, 0, 0] }}, {{ "name": "not in the scene" }}],
        "buffers": [{{ "uri": "data.bin", "byteLength": {} }}], "bufferViews": [{}], "accessors": [{}], "animations": [{}]
    }}"#,
        data.len(),
        views.join(","),
        accessors.join(","),
        written.join(",")
    );
    fs::write(folder.join("data.bin"), data).unwrap();
    let path = folder.join("model.gltf");
    fs::write(&path, json).unwrap();
    path
}

fn track<'a>(node: usize, property: &'a str, interpolation: &'a str, times: &'a [f32], values: &[&[f32]]) -> Track<'a> {
    Track { node, property, interpolation, times, values: values.concat() }
}

/// « raise » lève le bras d'un quart de tour en une seconde. « grab » avance la main d'un mètre en deux secondes.
fn arm(folder: &str) -> PathBuf {
    let raised = Quat::from_rotation_z(FRAC_PI_2).to_array();
    let raise = track(ARM, "rotation", "LINEAR", &[0.0, 1.0], &[&Quat::IDENTITY.to_array(), &raised]);
    let grab = track(HAND, "translation", "LINEAR", &[0.0, 2.0], &[&[2.0, 0.0, 0.0], &[3.0, 0.0, 0.0]]);
    write(folder, &[("raise", vec![raise]), ("grab", vec![grab])])
}

/// Une scène avec un exemplaire du modèle, et ce qu'il faut pour le regarder.
struct Stage {
    scene: Scene,
    root: Entity,
    // Le modèle envoie ses ressources par un canal : le recevoir le garde ouvert.
    _updates: AssetUpdates,
}

impl Stage {
    fn new(path: PathBuf, player: AnimationPlayer) -> Result<Self, CoreError> {
        let (assets, _updates) = Assets::new();
        let model = ModelFile::load(path)?.upload(&assets)?;
        let mut scene = Scene::new();
        let root = model.spawn(scene.world_mut());
        scene.world_mut().entity_mut(root).insert(player);
        Ok(Self { scene, root, _updates })
    }

    /// Un seul pas, de la durée voulue. Un vrai jeu en fait 60 par seconde.
    fn wait(&mut self, seconds: f32) {
        self.scene.update(Duration::from_secs_f32(seconds));
    }

    fn player(&mut self) -> Mut<'_, AnimationPlayer> {
        self.scene.world_mut().get_mut(self.root).unwrap()
    }

    fn node(&self, name: &str) -> Entity {
        self.scene.world().get::<SpawnedScene>(self.root).unwrap().entity(name).unwrap()
    }

    fn transform(&self, name: &str) -> Transform {
        *self.scene.world().get(self.node(name)).unwrap()
    }

    /// L'angle du bras, en radians.
    fn arm_angle(&self) -> f32 {
        let (axis, angle) = self.transform("arm").rotation.to_axis_angle();
        angle * axis.z.signum()
    }
}

#[track_caller]
fn assert_near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-4, "{actual} au lieu de {expected}");
}

#[test]
fn an_animation_moves_the_nodes() -> Result<(), CoreError> {
    let mut stage = Stage::new(arm("loop"), AnimationPlayer::new("raise"))?;
    stage.wait(0.5);
    assert_near(stage.arm_angle(), FRAC_PI_4); // à mi-chemin entre les deux clés
    assert_eq!(stage.transform("arm").translation, Vec3::Y, "seule la rotation est animée");
    // La main n'est pas animée, mais elle suit le bras.
    let hand = stage.scene.world_from_entity(stage.node("hand")).unwrap().w_axis.truncate();
    assert!(hand.abs_diff_eq(Vec3::new(2f32.sqrt(), 1.0 + 2f32.sqrt(), 0.0), 1e-4), "{hand}");

    stage.wait(0.75);
    assert_near(stage.arm_angle(), FRAC_PI_2 * 0.25); // la boucle a recommencé
    assert!(!stage.player().is_finished(), "une boucle ne finit jamais");

    stage.player().speed = -2.0;
    stage.wait(0.25);
    assert_near(stage.player().time(), 0.75); // en arrière, et par-dessus le début
    stage.player().paused = true;
    stage.wait(10.0);
    assert_near(stage.arm_angle(), FRAC_PI_2 * 0.75);
    Ok(())
}

#[test]
fn an_animation_played_once_keeps_its_last_pose() -> Result<(), CoreError> {
    let mut stage = Stage::new(arm("once"), AnimationPlayer::new("grab"))?;
    stage.player().play_once("raise");
    stage.wait(0.9);
    assert!(!stage.player().is_finished());
    stage.wait(5.0);
    assert!(stage.player().is_finished());
    assert_near(stage.arm_angle(), FRAC_PI_2);

    stage.player().play_once("raise"); // recommence
    stage.wait(0.5);
    assert_near(stage.arm_angle(), FRAC_PI_4);

    // À l'envers, en partant de la fin.
    stage.player().play_once("raise");
    stage.player().speed = -1.0;
    stage.player().seek(1.0);
    stage.wait(0.25);
    assert_near(stage.arm_angle(), FRAC_PI_2 * 0.75);
    assert!(!stage.player().is_finished());
    stage.wait(1.0);
    assert!(stage.player().is_finished());
    Ok(())
}

#[test]
fn another_animation_starts_from_the_rest_pose() -> Result<(), CoreError> {
    let mut stage = Stage::new(arm("change"), AnimationPlayer::new("raise"))?;
    stage.wait(0.5);
    stage.player().play("raise"); // déjà en cours : le jeu peut le demander à chaque pas
    stage.wait(0.25);
    assert_near(stage.player().time(), 0.75);

    stage.player().play("grab");
    stage.wait(1.0);
    assert_near(stage.transform("hand").translation.x, 2.5);
    assert_eq!(stage.arm_angle(), 0.0, "« grab » n'anime pas le bras : il n'est pas resté levé");

    // Un nom inconnu ne bloque pas un jeu qui attend la fin.
    stage.player().play_once("fly");
    stage.wait(0.3);
    assert!(stage.player().is_finished());
    assert_eq!(stage.transform("hand").translation.x, 2.0);
    Ok(())
}

/// Les systèmes du jeu passent après l'animation.
#[test]
fn the_game_has_the_last_word() -> Result<(), CoreError> {
    #[derive(Component)]
    struct Aim(Quat);

    let mut stage = Stage::new(arm("last word"), AnimationPlayer::new("raise"))?;
    stage.scene.add_systems(|mut aiming: Query<(&Aim, &mut Transform)>| aiming.iter_mut().for_each(|(aim, mut transform)| transform.rotation = aim.0));
    let (arm, target) = (stage.node("arm"), Quat::from_rotation_z(-1.0));
    stage.scene.world_mut().entity_mut(arm).insert(Aim(target));
    stage.wait(0.5);
    assert_eq!(stage.transform("arm").rotation, target);

    stage.scene.world_mut().entity_mut(arm).remove::<Aim>();
    stage.wait(0.25);
    assert_near(stage.arm_angle(), FRAC_PI_2 * 0.75); // l'animation reprend où elle en est

    let hand = stage.node("hand");
    stage.scene.world_mut().despawn(hand);
    stage.player().play("grab");
    stage.wait(0.1); // animer un nœud détruit est sans effet
    Ok(())
}

/// Deux exemplaires partagent les clés, mais chacun a son instant.
#[test]
fn each_copy_has_its_own_time() -> Result<(), CoreError> {
    let (assets, _updates) = Assets::new();
    let model = ModelFile::load(arm("copies"))?.upload(&assets)?;
    let names: Vec<_> = model.animations().iter().map(|animation: &Animation| (animation.name(), animation.duration())).collect();
    assert_eq!(names, [("raise", 1.0), ("grab", 2.0)]);

    let mut scene = Scene::new();
    let angles = [0.25, 0.5].map(|start| {
        let mut player = AnimationPlayer::new("raise");
        player.seek(start);
        let root = model.spawn(scene.world_mut());
        scene.world_mut().entity_mut(root).insert(player);
        root
    });
    scene.update(Duration::from_millis(250));
    let angles = angles.map(|root| {
        let arm = scene.world().get::<SpawnedScene>(root).unwrap().entity("arm").unwrap();
        scene.world().get::<Transform>(arm).unwrap().rotation.to_axis_angle().1
    });
    assert_near(angles[0], FRAC_PI_4);
    assert_near(angles[1], FRAC_PI_2 * 0.75);
    Ok(())
}

/// Le lecteur attend le modèle, et sa première image montre déjà la bonne pose, sans passer par la pose de départ.
#[test]
fn the_player_waits_for_the_model() {
    let (assets, _updates) = Assets::new();
    let model = Model::declare_file(arm("awaited"), &assets);
    let mut scene = Scene::new();
    let mut player = AnimationPlayer::new("raise");
    player.seek(0.5);
    let root = model.spawn(scene.world_mut());
    scene.world_mut().entity_mut(root).insert(player);
    scene.update(Duration::from_secs(5));
    assert_eq!(scene.world().get::<AnimationPlayer>(root).unwrap().time(), 0.5, "rien n'avance avant la lecture");

    model.request();
    while model.state() != AssetState::Ready {
        assert_ne!(model.state(), AssetState::Failed);
        std::thread::sleep(Duration::from_millis(1));
    }
    scene.build_view(0.0, &mut SceneView::default()); // aucun pas de simulation entre-temps
    let arm = scene.world().get::<SpawnedScene>(root).unwrap().entity("arm").unwrap();
    let up = scene.world().get::<RenderMatrix>(arm).unwrap().world_from_entity().transform_vector3(Vec3::X);
    assert!(up.abs_diff_eq(Vec3::new(1.0, 1.0, 0.0).normalize(), 1e-4), "{up}");
}

/// Les trois façons d'aller d'une clé à la suivante.
#[test]
fn each_interpolation_has_its_own_path() -> Result<(), CoreError> {
    let times = [1.0, 3.0];
    let step = track(HAND, "scale", "STEP", &times, &[&[1.0; 3], &[2.0; 3]]);
    let linear = track(ARM, "translation", "LINEAR", &times, &[&[0.0; 3], &[4.0; 3]]);
    // Pente d'arrivée, valeur, pente de départ. Départ à l'arrêt, arrivée à 4 mètres par seconde.
    let curve = track(HAND, "translation", "CUBICSPLINE", &times, &[&[9.0; 3], &[0.0; 3], &[0.0; 3], &[4.0; 3], &[4.0; 3], &[9.0; 3]]);
    let mut stage = Stage::new(write("interpolations", &[("", vec![step, linear, curve])]), AnimationPlayer::new("animation 0"))?;

    let mut values_at = |time: f32| {
        stage.player().paused = true;
        stage.player().seek(time);
        stage.wait(0.0);
        [stage.transform("hand").scale.x, stage.transform("arm").translation.x, stage.transform("hand").translation.x]
    };
    assert_eq!(values_at(0.5), [1.0, 0.0, 0.0], "avant la première clé");
    assert_eq!(values_at(2.0), [1.0, 2.0, 1.0]); // la courbe démarre plus lentement
    assert_eq!(values_at(2.999)[0], 1.0);

    stage.player().play_once("animation 0");
    stage.player().paused = false;
    stage.wait(10.0);
    assert_eq!((stage.transform("hand").scale.x, stage.transform("hand").translation.x), (2.0, 4.0), "après la dernière clé");
    Ok(())
}

#[test]
fn a_broken_animation_is_refused() {
    let reason = |folder: &str, track: Track| match ModelFile::load(write(folder, &[("walk", vec![track])])) {
        Err(CoreError::ModelInvalidContent { cause: ModelProblem::InvalidAnimation { animation, reason }, .. }) if animation == "animation n° 0 « walk »" => reason,
        other => panic!("une animation refusée était attendue : {other:?}"),
    };
    let one = [1.0f32; 3];
    assert!(reason("order", track(ARM, "scale", "LINEAR", &[1.0, 0.0], &[&one, &one])).contains("dans l'ordre"));
    assert!(reason("time", track(ARM, "scale", "LINEAR", &[0.0, f32::NAN], &[&one, &one])).contains("dans l'ordre"));
    assert!(reason("count", track(ARM, "scale", "LINEAR", &[0.0, 1.0], &[&one])).contains("1 valeurs pour 2 clés"));
    assert!(reason("slopes", track(ARM, "scale", "CUBICSPLINE", &[0.0], &[&one])).contains("1 valeurs pour 1 clés"));
    assert!(reason("infinite", track(ARM, "scale", "STEP", &[0.0], &[&[1.0, f32::INFINITY, 1.0]])).contains("vrais nombres"));
    assert!(reason("empty", track(ARM, "scale", "STEP", &[], &[])).contains("vides"));

    // Ces deux cas font paniquer le crate `gltf`.
    assert!(reason("node", track(3, "scale", "STEP", &[0.0], &[&one])).contains("n'existe pas"));
    assert!(reason("property", track(ARM, "color", "STEP", &[0.0], &[&one])).contains("n'existe pas"));

    // Un nœud d'une autre scène n'empêche pas de lire le reste.
    let elsewhere = write("elsewhere", &[("walk", vec![track(2, "scale", "STEP", &[0.0], &[&one])])]);
    assert_eq!(ModelFile::load(elsewhere).unwrap().animations()[0].duration(), 0.0);
}
