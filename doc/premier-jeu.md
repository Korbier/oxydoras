# Ton premier jeu

[Documentation](README.md)

À la fin de cette page, tu auras un petit jeu complet : un cube bleu ramasse huit boules, un panneau compte les prises, et la touche Entrée relance une partie gagnée.

![Un cube bleu et cinq boules dorées sur un sol vert, avec un panneau « Boules : 3 / 8 »](images/premier-jeu.png)

Il faut connaître les bases de Rust, et rien de Vulkan. L'installation est décrite dans la [page d'accueil](README.md#avant-tout--installer).

Le jeu terminé est dans l'exemple `1033_first_game`. Pour l'essayer tout de suite, ou comparer si tu es bloqué :

```sh
cargo run --release -p oxydoras-example --example 1033_first_game
```

## L'idée à retenir

Un jeu donne deux objets au moteur, qui les appelle au bon moment :

| Objet | Son rôle | Ses fichiers ici |
| --- | --- | --- |
| Un **`GameState`** | Ce que fait le jeu : les règles, le clavier, la victoire | `game.rs`, que tu vas écrire |
| Un **`Renderer`** | Ce qui s'affiche | `renderer.rs` et `scene_pass.rs`, que tu vas copier |

Ils ne se voient jamais. À chaque image, le jeu remplit une `SceneView`, une photo de ce qu'il y a à montrer, et le `Renderer` dessine cette photo.

## 1. Créer le projet

Un jeu est un crate à côté du moteur. Depuis la racine du dépôt :

```sh
cargo new my-game --vcs none
```

`cargo` l'ajoute tout seul à la liste `members` du `Cargo.toml` de la racine. Vérifie qu'il y est : le jeu partage ainsi les versions du moteur.

Remplace ensuite `my-game/Cargo.toml` :

```toml
[package]
name = "my-game"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
bevy_ecs.workspace = true                                # les entités et les systèmes du jeu
bytemuck = { version = "1", features = ["derive"] }      # pour la passe : envoyer des données au GPU
oxydoras-core = { path = "../oxydoras-core" }            # le moteur
oxydoras-ext-vulkan = { path = "../oxydoras-ext-vulkan" } # pour la passe
tracing-subscriber = { version = "0.3", default-features = false, features = ["fmt", "tracing-log"] } # les messages du moteur
```

## 2. Copier l'affichage

Le moteur ne fournit pas encore de passe toute faite pour dessiner une scène. Celle de l'exemple convient à n'importe quel jeu : lumières, textures, transparence et personnages animés compris.

Copie depuis `oxydoras-example/examples/1033_first_game` :

| Copier | Vers |
| --- | --- |
| `renderer.rs` | `my-game/src/renderer.rs` |
| `scene_pass.rs` | `my-game/src/scene_pass.rs` |
| le dossier `shaders` | `my-game/shaders` |

Dans `scene_pass.rs`, la constante `SHADERS` contient deux chemins. Enlève `/examples/1033_first_game` de chacun : il doit rester `"/shaders/scene.vert.spv"` et `"/shaders/scene.frag.spv"`.

Inutile de comprendre ces fichiers aujourd'hui. Un coup d'œil à `renderer.rs` suffit : il enchaîne trois passes, la scène, le [tone mapping](oxydoras-core/09-effets.md#tone-mapping), puis les panneaux. Sa fonction `panels` écrit le score.

## 3. Le point de départ

`my-game/src/main.rs` prépare tout, puis donne la main au moteur :

```rust
mod game;
mod renderer;
mod scene_pass;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::value_channel;

use crate::game::{Game, Hud};
use crate::renderer::GameRenderer;

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();

    let config = EngineConfig { window: WindowConfig { title: "Mon premier jeu".to_string(), ..Default::default() }, ..Default::default() };
    // Deux liens entre le jeu et le rendu : les ressources à envoyer au GPU, et le score à afficher.
    let (assets, updates) = Assets::new();
    let (hud_sender, hud_reader) = value_channel(Hud::default());
    Application::new(config, Box::new(Game::new(assets, hud_sender)), |context| Ok(Box::new(GameRenderer::new(context, updates, hud_reader)?))).run()?;
    Ok(())
}
```

- `tracing_subscriber` affiche les messages du moteur dans la console. Sans lui, tu ne verrais aucun avertissement.
- `Assets` a deux bouts : le jeu y met des formes et des couleurs, le `Renderer` les reçoit et les envoie au GPU.
- `value_channel` fait pareil pour une valeur à afficher, ici le score.
- `Application::new` reçoit la configuration, le premier état du jeu, et de quoi créer le `Renderer` une fois la fenêtre ouverte.

## 4. Un sol, un soleil, une caméra

Crée `my-game/src/game.rs`. Il commence par les `use` de toute la page. Rust signalera ceux qui ne servent pas encore : ces avertissements partiront au fil des étapes.

```rust
use std::f32::consts::{FRAC_PI_3, TAU};
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::{InputView, KeyCode};
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::ValueSender;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, Light, Scene, SceneView, SimulationStep, Transform};

/// Le côté du sol, en mètres.
const GROUND_SIZE: f32 = 16.0;

/// Ce que le panneau affiche.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hud {
    pub collected: u32,
    pub total: u32,
}

/// La partie en cours.
pub struct Game {
    scene: Scene,
    assets: Assets,
    hud: ValueSender<Hud>,
}

impl Game {
    pub fn new(assets: Assets, hud: ValueSender<Hud>) -> Self {
        let mut scene = Scene::new();
        spawn_decor(scene.world_mut(), &assets);

        Self { scene, assets, hud }
    }
}

/// Un sol et un soleil.
fn spawn_decor(world: &mut World, assets: &Assets) {
    let ground = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(0.12, 0.2, 0.12)));
    world.spawn((ground, Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(GROUND_SIZE, 0.2, GROUND_SIZE))));

    // Sans rotation, une lumière éclaire vers -Z. Celle-ci est penchée vers le sol.
    world.spawn((Light::directional(Vec3::ONE, 2.5), Transform::default().with_rotation(Quat::from_rotation_y(0.5) * Quat::from_rotation_x(-FRAC_PI_3))));
}
```

Une `Scene` contient des **entités**. Une entité n'est qu'un numéro : ce sont ses **composants** qui disent ce qu'elle est. `spawn` crée une entité avec ceux qu'on lui donne :

- le sol a une `Appearance`, une forme et une couleur, et un `Transform`, sa place et sa taille. C'est un cube aplati ;
- le soleil a une `Light` et un `Transform`, qui donne sa direction. Il n'a pas d'aspect, donc on ne le voit pas lui-même.

Les distances sont en mètres et les angles en radians. X va vers la droite, **Y vers le haut**, et Z vers toi.

Il reste à montrer la scène, et à pouvoir quitter. C'est le rôle de `GameState`, à la fin du même fichier :

```rust
impl GameState for Game {
    /// Une fois par image : retenir ce que le joueur demande.
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear(); // plus aucun état : le jeu s'arrête
        }
        Ok(())
    }

    /// Une fois par image : montrer la scène au rendu.
    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        let mut camera = Camera::new(Vec3::new(0.0, 13.0, 11.0));
        camera.look_at(Vec3::ZERO);
        view.cameras = Cameras::new(camera);
        view.ambient_light = Vec3::splat(0.15);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
```

`ambient_light` est la lumière qui arrive de partout. Sans elle, les faces à l'ombre seraient noires.

**Lance le jeu.** Un sol vert s'affiche, et Échap quitte :

```sh
cargo run -p my-game
```

## 5. Un joueur qui bouge

### Le créer

Ajoute une constante à côté de `GROUND_SIZE` :

```rust
/// En mètres par seconde.
const PLAYER_SPEED: f32 = 6.0;
```

Puis, sous `spawn_decor`, de quoi reconnaître le joueur et le créer :

```rust
/// Marque l'entité que le joueur dirige.
#[derive(Component)]
struct Player;

/// Ce que le joueur demande au clavier. De longueur 1, ou nulle à l'arrêt.
#[derive(Resource)]
struct Direction(Vec3);

fn spawn_player(world: &mut World, assets: &Assets) {
    let player = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(0.05, 0.25, 0.9)));
    // Un cube d'un mètre a son centre à 0,5 m du sol.
    world.spawn((Player, player, Transform::from_translation(Vec3::Y * 0.5)));
}
```

`Player` est un composant à toi. Il ne contient rien : il sert à retrouver cette entité parmi les autres. `Direction` est une **ressource**, une donnée unique pour toute la scène.

### Le faire avancer

Un **système** est une fonction, appelée 60 fois par seconde, qui demande les données dont elle a besoin :

```rust
/// Fait avancer le joueur, sans le laisser sortir du sol.
fn walk(step: Res<SimulationStep>, direction: Res<Direction>, mut players: Query<&mut Transform, With<Player>>) {
    let limit = GROUND_SIZE / 2.0 - 0.5;
    for mut transform in &mut players {
        let position = transform.translation + direction.0 * PLAYER_SPEED * step.0.as_secs_f32();
        transform.translation = position.clamp(Vec3::new(-limit, position.y, -limit), Vec3::new(limit, position.y, limit));
    }
}
```

La `Query` se lit : « le `Transform` de toutes les entités qui ont un `Player` ». `step` est la durée du pas : multipliée par une vitesse, elle donne une distance.

### Lire le clavier

```rust
/// La direction demandée au clavier, vue par la caméra : vers le haut de l'écran, c'est vers -Z.
fn read_direction(input: &InputView) -> Vec3 {
    let is_down = |keys: [KeyCode; 2]| f32::from(u8::from(keys.into_iter().any(|key| input.is_key_down(key))));
    // Les noms sont ceux d'un clavier QWERTY : ces touches sont ZQSD sur un AZERTY.
    let x = is_down([KeyCode::KeyD, KeyCode::ArrowRight]) - is_down([KeyCode::KeyA, KeyCode::ArrowLeft]);
    let z = is_down([KeyCode::KeyS, KeyCode::ArrowDown]) - is_down([KeyCode::KeyW, KeyCode::ArrowUp]);
    Vec3::new(x, 0.0, z).normalize_or_zero()
}
```

`is_key_down` est vrai tant que la touche est tenue, `is_key_pressed` seulement à l'image où elle vient d'être enfoncée. Sans `normalize_or_zero`, le joueur irait plus vite en diagonale.

### Brancher le tout

Dans `Game::new`, après `spawn_decor` :

```rust
        spawn_player(scene.world_mut(), &assets);
        scene.world_mut().insert_resource(Direction(Vec3::ZERO));
        scene.add_systems(walk);
```

Dans `input`, juste avant `Ok(())` :

```rust
        self.scene.world_mut().resource_mut::<Direction>().0 = read_direction(&frame.input);
```

Et une nouvelle fonction dans `impl GameState for Game`, entre `input` et `build_view` :

```rust
    /// Soixante fois par seconde, quel que soit l'écran : faire avancer le jeu.
    fn update(&mut self, step: Duration, commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);

        Ok(())
    }
```

`scene.update` lance tous les systèmes. **Lance le jeu** : le cube bleu se déplace.

Les trois fonctions ont chacune leur moment, et c'est la règle la plus importante du moteur. `input` **retient** ce que le joueur demande, `update` **l'applique**, `build_view` **le montre**. Déplacer le joueur directement dans `input` marcherait, mais il irait plus vite sur un écran rapide, avec un mouvement saccadé. La page [À savoir](oxydoras-core/02-a-savoir.md#trois-moments-trois-usages) explique pourquoi.

## 6. Des boules à ramasser

Deux constantes de plus :

```rust
const BALL_COUNT: u32 = 8;
/// En dessous de cette distance, le joueur ramasse la boule. En mètres.
const REACH: f32 = 0.9;
```

Sous `read_direction`, les boules et la règle du jeu :

```rust
/// Marque une boule à ramasser.
#[derive(Component)]
struct Ball;

/// Le nombre de boules ramassées.
#[derive(Resource)]
struct Collected(u32);

fn spawn_balls(world: &mut World, assets: &Assets) {
    let ball = Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::new(1.0, 0.6, 0.05)));
    for index in 0..BALL_COUNT {
        // En cercle autour du joueur, une sur deux plus loin.
        let angle = index as f32 / BALL_COUNT as f32 * TAU;
        let distance = if index % 2 == 0 { 3.5 } else { 6.0 };
        let position = Quat::from_rotation_y(angle) * Vec3::X * distance + Vec3::Y * 0.4;
        world.spawn((Ball, ball, Transform::from_translation(position).with_scale(Vec3::splat(0.6))));
    }
}

/// Enlève les boules que le joueur touche, et les compte.
fn collect(mut commands: Commands, mut collected: ResMut<Collected>, players: Query<&Transform, With<Player>>, balls: Query<(Entity, &Transform), With<Ball>>) {
    for player in &players {
        for (entity, ball) in &balls {
            if player.translation.distance(ball.translation) < REACH {
                commands.entity(entity).despawn();
                collected.0 += 1;
            }
        }
    }
}
```

Les huit boules partagent la même `Appearance` : la forme et la couleur ne sont envoyées qu'une fois au GPU.

Dans `Game::new`, après `add_systems(walk)` :

```rust
        spawn_balls(scene.world_mut(), &assets);
        scene.world_mut().insert_resource(Collected(0));
        scene.add_systems(collect.after(walk));
```

`after` fixe l'ordre. Les deux systèmes touchent à la place du joueur : sans ordre, le moteur affiche un avertissement en développement.

Enfin, dans `update`, après `self.scene.update(step)`, envoie le score au panneau :

```rust
        let collected = self.scene.world().resource::<Collected>().0;
        self.hud.send(Hud { collected, total: BALL_COUNT });
```

**Lance le jeu** : les boules disparaissent et le score monte.

## 7. Gagner et rejouer

La victoire est un second état, posé par-dessus la partie. Les états forment une pile : seul celui du dessus reçoit le clavier et avance, mais ceux du dessous restent visibles. Un menu pause se fait de la même façon.

À la fin de `game.rs` :

```rust
/// Toutes les boules sont ramassées. Posé sur la partie, qui reste visible mais n'avance plus.
struct Victory {
    assets: Assets,
    hud: ValueSender<Hud>,
}

impl GameState for Victory {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Enter) {
            commands.clear();
            commands.push(Box::new(Game::new(self.assets.clone(), self.hud.clone())));
        }
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        Ok(())
    }
}
```

Rejouer, c'est vider la pile et y poser une partie neuve. `Assets` et `ValueSender` se clonent sans rien recopier : c'est le même canal vers le rendu.

Dans `update`, après l'envoi du score :

```rust
        if collected == BALL_COUNT {
            commands.push(Box::new(Victory { assets: self.assets.clone(), hud: self.hud.clone() }));
        }
```

**Lance le jeu**, ramasse les huit boules, et appuie sur Entrée. C'est fini.

Pour jouer à pleine vitesse, ajoute `--release`. Sans lui, la compilation est plus rapide et les validation layers surveillent Vulkan : c'est le mode pour développer.

## Si quelque chose ne va pas

| Ce que tu vois | Cause probable |
| --- | --- |
| `cargo` ne trouve pas `my-game`, ou refuse `bevy_ecs.workspace` | `"my-game"` manque dans la liste `members` du `Cargo.toml` de la racine |
| Une erreur au démarrage cite un fichier `.spv` | Les deux chemins de `SHADERS`, à l'étape 2 |
| `#[derive(Component)]` ne compile pas | `bevy_ecs.workspace = true` manque dans le `Cargo.toml` du jeu |
| Un fond uni, sans sol | `self.scene.build_view` ou `view.cameras` manque dans `build_view`, ou `spawn_decor` dans `Game::new` |
| Le cube ne bouge pas | `self.scene.update(step)` ou `scene.add_systems(walk)` manque |

Pour le reste : [Erreurs et dépannage](oxydoras-core/11-erreurs.md).

## Et maintenant

Quelques idées, de la plus simple à la plus longue :

- **Un effet**, en une ligne dans `renderer.rs` : [Les effets](oxydoras-core/09-effets.md#les-ajouter).
- **Un bruit** à chaque boule ramassée : [Jouer un bruitage](oxydoras-core/12-audio.md#jouer-un-bruitage).
- **Une caméra** qui suit le joueur, comme dans l'exemple `1032_character`.
- **Un vrai personnage** à la place du cube : [Modèles 3D](oxydoras-core/13-modeles.md).
- **Un niveau dans un fichier**, modifiable sans recompiler : [SceneFile](oxydoras-core/05-scene.md#scenefile).

La suite du parcours est dans la [page d'accueil](README.md#je-fais-un-jeu). Le [casse-briques](../oxydoras-alpha/README.md) montre à quoi ressemble un jeu un peu plus grand, rangé en plusieurs fichiers.

`cargo test -p oxydoras-example` vérifie que le code de cette page est toujours celui de l'exemple.
