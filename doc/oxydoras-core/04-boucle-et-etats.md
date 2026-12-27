# 04. Boucle, états et entrées

[Sommaire](README.md) · Précédent : [Démarrage](03-demarrage.md) · Suivant : [Scène et caméras](05-scene.md)

## GameState

Un état est une situation du jeu, avec ses propres règles : un niveau, un menu, une pause. Toutes ses fonctions sont facultatives.

| Fonction | Appelée |
| --- | --- |
| `on_enter` | Quand l'état arrive sur la pile |
| `input` | Une fois par frame, pour l'état du dessus seulement |
| `update` | Une fois par pas de simulation |
| `build_view` | Une fois par frame, après les `update` |
| `on_exit` | Quand l'état quitte la pile, y compris à la fermeture du jeu |
| `blocks_update_below` | `true` par défaut : les états en dessous n'avancent plus |
| `blocks_render_below` | `false` par défaut : les états en dessous restent visibles |

Voici comment une demande du joueur traverse ces fonctions :

```rust
use std::time::Duration;
use bevy_ecs::prelude::Entity;
use oxydoras_core::error::GameError;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{Cameras, Scene, SceneView, Transform};

struct Level {
    scene: Scene,
    cameras: Cameras,
    player: Entity,
    /// -1, 0 ou 1 : ce que le joueur demande.
    direction: f32,
}

impl Level {
    /// En mètres par seconde.
    const SPEED: f32 = 6.0;
}

impl GameState for Level {
    /// 1. Retenir la demande.
    fn input(&mut self, frame: &FrameContext, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        let axis = |key| f32::from(u8::from(frame.input.is_key_down(key)));
        self.direction = axis(KeyCode::ArrowRight) - axis(KeyCode::ArrowLeft);
        Ok(())
    }

    /// 2. L'appliquer, à vitesse constante. `scene.update` passe en premier : il retient où était chaque entité.
    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        if let Some(mut transform) = self.scene.world_mut().get_mut::<Transform>(self.player) {
            transform.translation += Vec3::X * self.direction * Self::SPEED * step.as_secs_f32();
        }
        Ok(())
    }

    /// 3. Montrer le résultat.
    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
```

Dans un vrai jeu, le déplacement est plutôt dans un [système](05-scene.md#les-systèmes) : `scene.update` le lance alors au bon moment.

### Changer d'état

Les états forment une pile. Ouvrir une pause, c'est la poser sur le niveau ; la fermer, c'est l'enlever.

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::input::KeyCode;

struct MainMenu;
impl GameState for MainMenu {}

struct Pause;

impl GameState for Pause {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.pop(); // retour au jeu
        }
        if frame.input.is_key_pressed(KeyCode::Backspace) {
            commands.clear(); // enlève aussi le niveau
            commands.push(Box::new(MainMenu));
        }
        Ok(())
    }
}
```

Les commandes s'appliquent dans l'ordre, après `input` et après chaque pas d'`update`. Le jeu s'arrête si la pile est vide à ce moment-là : `clear` puis `push` ne le ferme donc pas.

| État posé sur le niveau | `blocks_update_below` | `blocks_render_below` |
| --- | --- | --- |
| Menu pause | `true` | `false` |
| Score affiché par-dessus | `false` | `false` |
| Écran plein, comme un inventaire | `true` | `true` |

Même avec `blocks_update_below` à `false`, seul l'état du dessus reçoit les entrées.

Tous les états visibles remplissent la même `SceneView`, du plus bas au plus haut. Celui du dessus complète ou remplace ce que les autres y ont mis.

## Le pas fixe

La simulation avance par pas de 1/60 de seconde, quelle que soit la vitesse de l'écran. Le jeu se comporte ainsi pareil partout. À chaque frame, `FrameClock` calcule combien de pas il faut :

| Écran | Pas par frame |
| --- | --- |
| 30 images par seconde | 2 |
| 60 images par seconde | 1 |
| 144 images par seconde | 0 ou 1 |

**L'interpolation.** À 144 images par seconde, la plupart des frames tombent entre deux pas. `build_view` reçoit donc un nombre de 0 à 1, qui dit où. `Scene::build_view` s'en sert pour placer chaque entité entre ses deux dernières positions : le mouvement reste fluide.

**Le retard est limité** à 5 pas par frame, soit 83 ms. Au-delà, le jeu ralentit au lieu de courir après le temps perdu.

`Application` tient cette horloge toute seule. `FrameClock` sert aussi seule, dans un test ou un outil.

## Les entrées

`frame.input` est une `InputView` : l'état du clavier et de la souris, figé pendant toute la frame.

| Question | Méthode |
| --- | --- |
| La touche est-elle tenue ? | `is_key_down` |
| Vient-elle d'être enfoncée ? | `is_key_pressed`, même si elle est déjà relâchée |
| Vient-elle d'être relâchée ? | `is_key_released` |
| Les mêmes, pour la souris | `is_mouse_button_down`, `_pressed`, `_released` |
| Où est le curseur ? | `mouse_position`, en pixels, `None` hors de la fenêtre |
| De combien la souris a-t-elle bougé ? | `mouse_delta`, pour tourner une caméra |
| Et la molette ? | `scroll_delta`, en lignes |
| Quel texte a été tapé ? | `text`, accents et majuscules compris |

À retenir :

- **Une `KeyCode` est une place sur le clavier**, nommée d'après un clavier américain. `KeyCode::KeyW` est le Z d'un clavier AZERTY : les touches de déplacement sont au même endroit partout. Pour du texte, prends `text()`.
- **`mouse_delta` est déjà une distance** : ne la multiplie pas par la durée de la frame.
- **Quand la fenêtre perd le focus**, toutes les touches sont relâchées. Aucune ne reste coincée.
- **Le jeu reçoit aussi les clics faits sur un panneau** de débogage. Voir [Partager la souris](10-debogage.md#partager-la-souris-et-le-clavier).

Pour un test, `Input` accepte des événements inventés :

```rust
use oxydoras_core::input::{ElementState, Input, KeyCode};

let mut input = Input::default();
input.key_event(KeyCode::Space, ElementState::Pressed);
let view = input.take_view();
assert!(view.is_key_pressed(KeyCode::Space));
```

## Voir aussi

- Tests [`002_input.rs`](../../oxydoras-core/tests/002_input.rs), [`003_frame_clock.rs`](../../oxydoras-core/tests/003_frame_clock.rs), [`004_game_states.rs`](../../oxydoras-core/tests/004_game_states.rs).
