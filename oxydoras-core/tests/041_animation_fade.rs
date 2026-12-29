//! Exemple : passer d'une animation à l'autre sans saut, et en changer depuis l'inspecteur.
//!
//! Le modèle est écrit par le test : un corps et une tête, sans mesh. Dans ses animations, tout est immobile : ce qui bouge vient donc du fondu.

use std::f32::consts::FRAC_PI_2;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::error::CoreError;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::rendering::asset::{AssetUpdates, Assets};
use oxydoras_core::scene::{AnimationPlayer, AnimationView, ModelFile, Scene, SceneEdit, SceneView, SpawnedScene, Transform};

/// « stand » laisse le corps à 1 m de haut. « crouch » le descend à 0 et tourne la tête d'un quart de tour. « jump » le monte à 3 m. Toutes durent une
/// seconde. Dans le fichier, le corps est à 1 m et la tête est droite.
const JSON: &str = r#"{
    "asset": { "version": "2.0" },
    "scenes": [{ "nodes": [0] }],
    "nodes": [{ "name": "body", "translation": [0, 1, 0], "children": [1] }, { "name": "head" }],
    "animations": [
        { "name": "stand", "samplers": [{ "input": 0, "output": 1 }], "channels": [{ "sampler": 0, "target": { "node": 0, "path": "translation" } }] },
        { "name": "crouch", "samplers": [{ "input": 0, "output": 2 }, { "input": 0, "output": 4 }], "channels": [
            { "sampler": 0, "target": { "node": 0, "path": "translation" } }, { "sampler": 1, "target": { "node": 1, "path": "rotation" } }
        ] },
        { "name": "jump", "samplers": [{ "input": 0, "output": 3 }], "channels": [{ "sampler": 0, "target": { "node": 0, "path": "translation" } }] }
    ],
    "buffers": [{ "uri": "data.bin", "byteLength": 112 }],
    "bufferViews": [{ "buffer": 0, "byteLength": 112 }],
    "accessors": [
        { "bufferView": 0, "byteOffset": 0, "componentType": 5126, "count": 2, "type": "SCALAR" },
        { "bufferView": 0, "byteOffset": 8, "componentType": 5126, "count": 2, "type": "VEC3" },
        { "bufferView": 0, "byteOffset": 32, "componentType": 5126, "count": 2, "type": "VEC3" },
        { "bufferView": 0, "byteOffset": 56, "componentType": 5126, "count": 2, "type": "VEC3" },
        { "bufferView": 0, "byteOffset": 80, "componentType": 5126, "count": 2, "type": "VEC4" }
    ]
}"#;

struct Stage {
    scene: Scene,
    root: Entity,
    // Le modèle envoie ses ressources par un canal : le recevoir le garde ouvert.
    _updates: AssetUpdates,
}

impl Stage {
    /// `folder` : propre à chaque test, car ils tournent en même temps.
    fn new(folder: &str) -> Result<Self, CoreError> {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fades").join(folder);
        fs::create_dir_all(&folder).unwrap();
        let heights = [1.0, 0.0, 3.0].map(|y| [0.0, y, 0.0, 0.0, y, 0.0]).concat();
        let turned = Quat::from_rotation_y(FRAC_PI_2).to_array();
        let data: Vec<u8> = [0.0, 1.0f32].into_iter().chain(heights).chain(turned).chain(turned).flat_map(f32::to_le_bytes).collect();
        fs::write(folder.join("data.bin"), data).unwrap();
        fs::write(folder.join("model.gltf"), JSON).unwrap();

        let (assets, _updates) = Assets::new();
        let model = ModelFile::load(folder.join("model.gltf"))?.upload(&assets)?;
        let mut scene = Scene::new();
        let root = model.spawn(scene.world_mut());
        Ok(Self { scene, root, _updates })
    }

    fn playing(folder: &str, name: &str) -> Result<Self, CoreError> {
        let mut stage = Self::new(folder)?;
        stage.scene.world_mut().entity_mut(stage.root).insert(AnimationPlayer::new(name));
        Ok(stage)
    }

    fn wait(&mut self, seconds: f32) {
        self.scene.update(Duration::from_secs_f32(seconds));
    }

    fn player(&mut self) -> Mut<'_, AnimationPlayer> {
        self.scene.world_mut().get_mut(self.root).unwrap()
    }

    fn transform(&mut self, name: &str) -> Mut<'_, Transform> {
        let node = self.scene.world().get::<SpawnedScene>(self.root).unwrap().entity(name).unwrap();
        self.scene.world_mut().get_mut(node).unwrap()
    }

    fn height(&mut self) -> f32 {
        self.transform("body").translation.y
    }

    /// En radians.
    fn head_angle(&mut self) -> f32 {
        self.transform("head").rotation.to_axis_angle().1
    }
}

#[track_caller]
fn assert_near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-3, "{actual} au lieu de {expected}");
}

#[test]
fn a_change_is_gradual() -> Result<(), CoreError> {
    let mut stage = Stage::playing("gradual", "crouch")?;
    stage.wait(0.0);
    assert_near(stage.height(), 0.0); // la première animation commence sans fondu : il n'y a rien avant elle

    stage.player().play("jump");
    let mut previous = 0.0;
    for step in 1..=10 {
        stage.wait(AnimationPlayer::DEFAULT_FADE / 10.0);
        let height = stage.height();
        assert!(height > previous && height - previous < 0.5, "pas n° {step} : de {previous} à {height}");
        if step == 5 {
            assert_near(height, 1.5); // à mi-chemin
            // « jump » n'anime pas la tête : elle revient doucement comme dans le fichier.
            assert_near(stage.head_angle(), FRAC_PI_2 / 2.0);
        }
        previous = height;
    }
    stage.wait(0.01); // dix dixièmes ne font pas toujours tout à fait un
    assert_near(stage.height(), 3.0);
    assert_near(stage.head_angle(), 0.0);

    // Le fondu fini, la tête est au jeu : l'animation n'y touche plus.
    stage.transform("head").rotation = Quat::from_rotation_y(1.0);
    stage.wait(0.1);
    assert_near(stage.head_angle(), 1.0);
    Ok(())
}

#[test]
fn an_interrupted_fade_does_not_jump() -> Result<(), CoreError> {
    let mut stage = Stage::playing("interrupted", "crouch")?;
    stage.wait(0.0);
    stage.player().play("jump");
    stage.wait(0.1);
    let (height, angle) = (stage.height(), stage.head_angle());

    stage.player().play("stand");
    stage.wait(0.001);
    assert!((stage.height() - height).abs() < 0.01 && (stage.head_angle() - angle).abs() < 0.01, "il repart d'où il en est");
    stage.wait(0.2);
    assert_near(stage.height(), 1.0);
    assert_near(stage.head_angle(), 0.0); // ni « jump » ni « stand » ne l'animent, mais « crouch » l'avait tournée
    Ok(())
}

#[test]
fn the_game_sets_the_fade() -> Result<(), CoreError> {
    let mut stage = Stage::playing("settings", "crouch")?;
    stage.wait(0.0);
    stage.player().fade = 0.0;
    stage.player().play("jump");
    stage.wait(0.0);
    assert_near(stage.height(), 3.0); // d'un coup
    assert_near(stage.head_angle(), 0.0);

    // En secondes de jeu, quelle que soit la vitesse de l'animation.
    (stage.player().fade, stage.player().speed) = (1.0, 5.0);
    stage.player().play("stand");
    stage.wait(0.5);
    assert_near(stage.height(), 2.0);
    // En pause, tout est figé, même un fondu.
    stage.player().paused = true;
    stage.wait(10.0);
    assert_near(stage.height(), 2.0);
    stage.player().paused = false;
    stage.wait(0.5);
    assert_near(stage.height(), 1.0);

    // Un nom inconnu ramène doucement à la pose du fichier.
    stage.player().play("crouch");
    stage.wait(1.0);
    stage.player().play_once("fly");
    stage.wait(0.5);
    assert!(stage.player().is_finished(), "un jeu qui attend la fin n'est pas bloqué");
    assert_near(stage.height(), 0.5);
    stage.wait(0.5);
    assert_near(stage.height(), 1.0);
    Ok(())
}

/// Ce que montre l'inspecteur, et ce que font ses réglages.
#[test]
fn the_inspector_changes_the_animation() -> Result<(), CoreError> {
    let mut stage = Stage::new("inspector")?;
    let root = stage.root;
    let view = |stage: &mut Stage| {
        let mut view = SceneView::default();
        stage.scene.list_entities(&mut view);
        let entities = view.entities.unwrap();
        assert!(entities[1..].iter().all(|entity| entity.animation.is_none()), "seulement sur la racine");
        entities[0].animation.clone().unwrap()
    };
    let names = ["stand", "crouch", "jump"].map(String::from).to_vec();
    let expected = AnimationView { names, name: String::new(), time: 0.0, duration: 0.0, speed: 1.0, paused: false };
    assert_eq!(view(&mut stage), expected, "le modèle n'a pas encore de lecteur");

    stage.scene.apply(SceneEdit::PlayAnimation(root, "crouch".to_string()));
    stage.scene.apply(SceneEdit::SeekAnimation(root, 0.25));
    stage.scene.apply(SceneEdit::SetAnimationSpeed(root, 2.0));
    stage.scene.apply(SceneEdit::SetAnimationSpeed(root, f32::NAN)); // sans effet
    stage.wait(0.125);
    stage.scene.apply(SceneEdit::SetAnimationPaused(root, true));
    stage.wait(0.125);
    assert_eq!(view(&mut stage), AnimationView { name: "crouch".to_string(), time: 0.5, duration: 1.0, speed: 2.0, paused: true, ..expected });
    assert_near(stage.height(), 0.0);

    // Une entité qui n'est pas un modèle, ou qui n'existe plus.
    let other = stage.scene.world_mut().spawn(Transform::from_translation(Vec3::X)).id();
    stage.scene.apply(SceneEdit::PlayAnimation(other, "crouch".to_string()));
    assert!(stage.scene.world().get::<AnimationPlayer>(other).is_none());
    stage.scene.world_mut().despawn(other);
    stage.scene.apply(SceneEdit::PlayAnimation(other, "crouch".to_string()));
    stage.scene.apply(SceneEdit::SeekAnimation(other, 0.0));
    Ok(())
}
