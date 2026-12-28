# 05. Scène et caméras

[Sommaire](README.md) · Précédent : [Boucle, états et entrées](04-boucle-et-etats.md) · Suivant : [Ressources](06-ressources.md)

## Scene

Une `Scene` contient les entités du jeu et les systèmes qui les font avancer. Elle s'appuie sur `bevy_ecs`, que le jeu utilise directement :

- une **entité** n'est qu'un numéro ;
- ses **composants** disent ce qu'elle est : un `Transform` lui donne une place, une `Appearance` un aspect ;
- un **système** est une fonction, lancée à chaque pas, qui demande les composants dont elle a besoin.

```rust
use std::time::Duration;
use bevy_ecs::prelude::*;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Scene, SceneView, SimulationStep, Transform};

/// Un composant du jeu, en mètres par seconde.
#[derive(Component)]
struct Velocity(Vec3);

/// Un système.
fn move_objects(step: Res<SimulationStep>, mut moving: Query<(&Velocity, &mut Transform)>) {
    for (velocity, mut transform) in &mut moving {
        transform.translation += velocity.0 * step.0.as_secs_f32();
    }
}

let (assets, _updates) = Assets::new(); // `_updates` va au `Renderer`
let mut scene = Scene::new();
scene.add_systems(move_objects);

let ball = Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::ONE));
scene.world_mut().spawn((ball, Transform::from_translation(Vec3::Y), Velocity(Vec3::X)));

scene.update(Duration::from_millis(16)); // dans `GameState::update`
let mut view = SceneView::default();
scene.build_view(1.0, &mut view); // dans `GameState::build_view`
assert_eq!(view.objects.len(), 1);
```

### Les systèmes

- La durée du pas est dans `Res<SimulationStep>`.
- Entre deux systèmes qui touchent aux mêmes composants, choisis l'ordre : `scene.add_systems((first, second).chain())`. Sans cela, un avertissement s'affiche en développement.
- Pour créer ou détruire des entités depuis un système, demande `Commands`.

### Les composants du moteur

| Composant | Qui l'ajoute | Rôle |
| --- | --- | --- |
| `Transform` | Le jeu | Position, rotation et taille, par rapport au parent |
| `Appearance` | Le jeu | Le mesh et le matériau. Sans elle, l'entité n'est pas dessinée |
| `Light` | Le jeu | Une [lumière](#les-lumières), à la place de l'entité |
| `Hidden` | Le jeu | Cache l'entité et ses descendants, et éteint leurs lumières |
| `ChildOf` | Le jeu | Le parent. Vient de `bevy_ecs` |
| `Name` | Le jeu, ou un `SceneFile` | Un nom, montré par l'[inspecteur](10-debogage.md#linspecteur-de-scène). Vient de `bevy_ecs` |
| `PreviousTransform` | Le moteur | La place au pas précédent, pour l'interpolation |
| `RenderMatrix` | Le moteur | La place affichée. Ne sert qu'au rendu |

**Téléporter une entité** : change son `Transform`, puis appelle `PreviousTransform::forget`. Sans cela, elle glisse jusqu'à sa nouvelle place pendant un pas.

### La hiérarchie

Une entité avec `ChildOf(parent)` suit son parent partout, et disparaît avec lui. Son `Transform` est relatif au parent. Pour connaître sa place dans le monde, un système demande `WorldTransforms` :

```rust
use bevy_ecs::prelude::*;
use oxydoras_core::scene::{Transform, WorldTransforms};

#[derive(Component)]
struct Cannon;

fn fire(cannons: Query<Entity, With<Cannon>>, transforms: WorldTransforms, mut commands: Commands) {
    for cannon in &cannons {
        // Le canon suit sa tourelle : son `Transform` seul ne dit pas où il est.
        let Some(world_from_cannon) = transforms.world_from_entity(cannon) else { continue };
        commands.spawn(Transform::from_translation(world_from_cannon.w_axis.truncate()));
    }
}
```

Un tel système lit tous les `Transform`, donc il ne peut pas les modifier. Fais-le dans un second système.

### Montrer et cacher

Ajoute `Hidden` pour cacher, enlève-le pour montrer. L'entité continue de vivre : ses systèmes tournent.

```rust
use bevy_ecs::prelude::Entity;
use oxydoras_core::scene::{Hidden, Scene};

fn set_hidden(scene: &mut Scene, entity: Entity, hidden: bool) {
    let mut entity = scene.world_mut().entity_mut(entity);
    if hidden {
        entity.insert(Hidden);
    } else {
        entity.remove::<Hidden>();
    }
}
```

### Les lumières

Une lumière est un composant, `Light`, posé sur une entité. Le `Transform` donne sa place et sa direction : sans rotation, elle éclaire vers -Z, comme une caméra. Attachée à un parent, elle le suit.

| Sorte | Créer | Ce qui compte |
| --- | --- | --- |
| Directionnelle, comme le soleil | `Light::directional(color, intensity)` | Sa direction. Aussi forte partout |
| Ponctuelle, comme une ampoule | `Light::point(color, intensity, range)` | Sa place. Deux fois plus loin, quatre fois moins de lumière, et plus rien à `range` mètres |
| Projecteur, comme un phare | `Light::spot(color, intensity, range, angle)` | Sa place et sa direction. `angle`, en radians, va de l'axe au bord du cône |

```rust
use std::f32::consts::FRAC_PI_4;
use bevy_ecs::prelude::{ChildOf, Entity};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::scene::{Light, Scene, SceneView, Transform};

fn add_lights(scene: &mut Scene, mech: Entity) {
    let world = scene.world_mut();
    // Un soleil, à mi-hauteur dans le ciel.
    world.spawn((Light::directional(Vec3::ONE, 1.0), Transform::default().with_rotation(Quat::from_rotation_x(-FRAC_PI_4))));
    // Le phare du mech : il avance et tourne avec lui.
    world.spawn((Light::spot(Vec3::ONE, 40.0, 15.0, 0.3), Transform::from_translation(Vec3::Y * 2.0), ChildOf(mech)));
}

/// Dans `GameState::build_view`.
fn show(scene: &mut Scene, interpolation: f32, view: &mut SceneView) {
    view.ambient_light = Vec3::splat(0.03); // pour que les ombres ne soient pas noires
    scene.build_view(interpolation, view);
}
```

- `intensity` est la lumière reçue à un mètre ou, pour une lumière directionnelle, partout. À 10 mètres, une ampoule de 100 éclaire comme un soleil de 1.
- Une lumière ne se voit pas elle-même. Pour montrer l'ampoule, ajoute une `Appearance` avec un matériau `emissive`.
- Les objets ne font pas encore d'ombre : la lumière traverse les murs.
- Rien n'est éclairé tout seul : le shader de ta passe doit s'en servir. Voir [Rendu](07-rendu.md#les-lumières).

## SceneFile

Un niveau peut se décrire dans un fichier TOML. Le fichier dit où sont les choses et ce qui les éclaire, et le jeu leur ajoute ses propres composants.

```toml
ambient_light = [0.03, 0.03, 0.03]

[camera]
position = [0, 6, 12]
target = [0, 0, 0]

[[entities]]
name = "mech"
translation = [2, 0, 0]

[[entities]]
name = "turret"
parent = "mech"
translation = [0, 1.5, 0]
rotation = [0, 90, 0]   # en degrés
shape = "cube"
color = [0.8, 0.2, 0.2]
light = { kind = "spot", color = [1, 0.9, 0.7], intensity = 40, range = 15, angle = 20 }
```

```rust
use bevy_ecs::prelude::*;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::error::CoreError;
use oxydoras_core::scene::{Cameras, Scene, SceneFile};

#[derive(Component)]
struct Turret;

fn load_level(scene: &mut Scene, assets: &Assets) -> Result<(Cameras, Entity), CoreError> {
    let file = SceneFile::load("level.toml")?;
    let level = file.spawn(scene.world_mut(), assets);

    let turret = level.entity("turret")?;
    scene.world_mut().entity_mut(turret).insert(Turret);

    // `despawn(level.root())` enlèvera tout le niveau d'un coup.
    Ok((Cameras::new(file.camera().unwrap_or_default()), level.root()))
}
```

| Clé de `[[entities]]` | Sens | Si absente |
| --- | --- | --- |
| `name` | Unique dans le fichier | Sans nom |
| `parent` | Le nom d'une autre entité, placée avant ou après | Aucun |
| `translation`, `rotation`, `scale` | En mètres, en degrés, et une taille par axe | `[0, 0, 0]`, `[0, 0, 0]`, `[1, 1, 1]` |
| `shape` | `triangle`, `square`, `cube` ou `sphere` | Rien à dessiner |
| `color` | De 0 à 1 | Blanc |
| `metallic`, `roughness`, `emissive` | Comme dans un [`Material`](06-ressources.md#material) | `0`, `0.5`, `[0, 0, 0]` |
| `light` | Une [lumière](#les-lumières), à la place de l'entité et tournée comme elle | Aucune |
| `hidden` | Cache l'entité et ses enfants | `false` |

`[camera]` accepte aussi `vertical_fov`, en degrés, `near` et `far`. Une erreur dans le fichier dit quelle entité corriger, et la scène en cours reste intacte.

| Clé de `light` | Sens | Si absente |
| --- | --- | --- |
| `kind` | `directional`, `point` ou `spot` | Obligatoire |
| `color` | De 0 à 1 | Blanc |
| `intensity` | La lumière reçue à un mètre | `1` |
| `range` | En mètres, pour `point` et `spot` | Obligatoire pour ces deux-là |
| `angle` | De l'axe au bord du cône, en degrés, pour `spot` | Obligatoire pour lui |
| `inner_angle` | De l'axe à l'endroit où la lumière commence à faiblir, en degrés, pour `spot` | 80 % de `angle` |

Une clé qui ne sert à rien, comme `range` pour une lumière directionnelle, est refusée : c'est sans doute une erreur de `kind`.

`ambient_light` se place en haut du fichier, avant `[camera]`. Comme la caméra, elle n'est pas une entité : le jeu la demande avec `file.ambient_light()`, puis la met dans la vue, dans `build_view`. L'exemple [`1020_night_scene`](../../oxydoras-example/examples/1020_night_scene/main.rs) le fait, et relit son fichier quand on appuie sur R.

## Les caméras

Une `Camera` a une position, une direction (`yaw`, de gauche à droite, et `pitch`, de haut en bas) et une `Projection`. `Cameras` en tient une ou plusieurs, dont une principale. Le jeu les garde, et les copie dans la vue à chaque frame.

```rust
use oxydoras_core::glam::Vec3;
use oxydoras_core::scene::{Camera, Cameras};

let mut player = Camera::new(Vec3::new(0.0, 2.0, 5.0));
player.look_at(Vec3::ZERO);
player.projection.vertical_fov = 75_f32.to_radians();
let mut cameras = Cameras::new(player);

let mut above = Camera::new(Vec3::new(0.0, 50.0, 0.0));
above.look_at(Vec3::ZERO);
let above = cameras.add(above);
cameras.set_main(above); // changer d'angle
```

Par défaut, l'angle de vue vertical est de 60°, et tout est dessiné entre 0,1 et 1000 m.

Le `Renderer` obtient la matrice à donner au shader avec `view.cameras.main().clip_from_world(frame.aspect_ratio())`.

### FreeCameraController

Pour se promener dans la scène, comme dans un éditeur : ZQSD ou les flèches pour avancer, page précédente et suivante pour monter et descendre, la souris avec le bouton droit tenu pour tourner.

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::scene::{Cameras, FreeCameraController};

struct Level {
    cameras: Cameras,
    controller: FreeCameraController, // créé avec `FreeCameraController::new(cameras.main_id())`
}

impl GameState for Level {
    fn input(&mut self, frame: &FrameContext, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        Ok(())
    }
}
```

Il va dans `input`, donc à chaque image. Ses champs `speed`, `sensitivity` et `invert_y` se règlent.

## SceneView

Ce que le jeu montre au rendu. `build_view` la remplit, et elle repart de zéro à chaque frame.

| Champ | Contenu | Rempli par |
| --- | --- | --- |
| `cameras` | Les caméras | Le jeu |
| `objects` | Ce qu'il y a à dessiner : une matrice, un mesh et un matériau par objet | `Scene::build_view` |
| `awaited_models` | Les [modèles](13-modeles.md#le-poser-avant-de-lavoir-lu) posés mais pas encore lus, que le dessin réclame | `Scene::build_view` |
| `lights` | Les lumières allumées, à leur place dans le monde | `Scene::build_view` |
| `ambient_light` | La lumière qui a rebondi partout. Noire par défaut | Le jeu |
| `tone_mapping` | La courbe et l'exposition, pour le [tone mapping](09-effets.md#tone-mapping) | Le jeu |
| `disabled_passes` | Les passes à [couper](08-render-graph.md#couper-une-passe) | Le jeu |
| `entities` | L'arbre des entités, pour l'[inspecteur](10-debogage.md#linspecteur-de-scène) | `Scene::list_entities` |
| `frame` | Le temps écoulé, les entrées et les mesures de temps | Le moteur |

## Voir aussi

- Exemples [`1003_cubes`](../../oxydoras-example/examples/1003_cubes/main.rs), [`1004_solar_system`](../../oxydoras-example/examples/1004_solar_system/main.rs), [`1005_scene_file`](../../oxydoras-example/examples/1005_scene_file/main.rs), [`1019_lights`](../../oxydoras-example/examples/1019_lights/main.rs), [`1020_night_scene`](../../oxydoras-example/examples/1020_night_scene/main.rs), et [`1027_level`](../../oxydoras-example/examples/1027_level/main.rs) pour un niveau en plusieurs pièces.
- Tests [`006_camera.rs`](../../oxydoras-core/tests/006_camera.rs), [`007_scene_view.rs`](../../oxydoras-core/tests/007_scene_view.rs), [`008_cameras.rs`](../../oxydoras-core/tests/008_cameras.rs), [`012_scene.rs`](../../oxydoras-core/tests/012_scene.rs), [`013_objects.rs`](../../oxydoras-core/tests/013_objects.rs), [`014_scene_file.rs`](../../oxydoras-core/tests/014_scene_file.rs), [`029_lights.rs`](../../oxydoras-core/tests/029_lights.rs), [`036_priorities.rs`](../../oxydoras-core/tests/036_priorities.rs).
