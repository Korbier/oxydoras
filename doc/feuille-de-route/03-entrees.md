# 03. Entrées

[Sommaire](README.md) · Précédent : [Fenêtre et game loop](02-fenetre-et-game-loop.md) · Suivant : [ECS et scène](04-ecs-et-scene.md)

## But

Que le jeu demande « le joueur vient-il de sauter ? », sans connaître winit ni le nom des touches.

## Ce qu'on a déjà

L'état brut existe depuis le 26 décembre 2026 : [`oxydoras-core/src/input`](../../oxydoras-core/src/input/mod.rs). Il suit l'ancien moteur plutôt que les extraits de cette fiche : une `InputView` figée par frame, lue par l'état de jeu dans `input`, et jamais dans la mise à jour à pas fixe. Le [problème du pas fixe](#le-problème-du-pas-fixe) ne se pose alors plus. Restent les actions et la capture par imgui.

## Deux niveaux

1. **L'état brut** (`Input`) : quelles touches sont enfoncées, lesquelles viennent de l'être, combien la souris a bougé.
2. **Les actions** : « sauter », « avancer ». Une table les relie aux touches, donc un joueur peut les changer.

Commence par le premier. Le second s'ajoute par-dessus en une cinquantaine de lignes, quand `alpha` aura plus de quelques touches.

```rust
/// L'état des entrées, tel que le voit la simulation. Aucun type de Vulkan ni du rendu.
#[derive(Resource, Debug, Default, Clone)]
pub struct Input {
    keys: ButtonSet<KeyCode>,
    mouse_buttons: ButtonSet<MouseButton>,
    /// Déplacement brut de la souris depuis le dernier `end_step`, pour tourner une caméra.
    mouse_motion: Vec2,
}

#[derive(Debug, Clone)]
struct ButtonSet<T> {
    held: HashSet<T>,
    pressed: HashSet<T>,
    released: HashSet<T>,
}

impl Input {
    /// `winit` répète les touches maintenues : `insert` renvoie `false`, et `pressed` ne change pas.
    pub fn key_event(&mut self, key: KeyCode, state: ElementState) {
        self.keys.set(key, state);
    }

    pub fn is_held(&self, key: KeyCode) -> bool {
        self.keys.held.contains(&key)
    }

    /// Vrai pendant un seul pas de simulation.
    pub fn just_pressed(&self, key: KeyCode) -> bool {
        self.keys.pressed.contains(&key)
    }

    /// À la fin de chaque pas : les fronts ont été vus une fois. Une frame sans pas les garde pour la suivante.
    pub fn end_step(&mut self) {
        self.keys.clear_edges();
        self.mouse_buttons.clear_edges();
        self.mouse_motion = Vec2::ZERO;
    }

    /// La fenêtre perd le focus : les relâchements qui suivent iront à une autre application.
    pub fn release_all(&mut self) {
        self.keys.release_all();
        self.mouse_buttons.release_all();
    }
}
```

Un *front* est le moment où une touche s'enfonce ou se relâche. Les fronts se déduisent de l'ensemble des touches maintenues, ce qui règle au passage la répétition automatique de Windows :

```rust
impl<T: Copy + Eq + std::hash::Hash> ButtonSet<T> {
    fn set(&mut self, button: T, state: ElementState) {
        match state {
            ElementState::Pressed if self.held.insert(button) => drop(self.pressed.insert(button)),
            ElementState::Released if self.held.remove(&button) => drop(self.released.insert(button)),
            _ => {}
        }
    }

    fn clear_edges(&mut self) {
        self.pressed.clear();
        self.released.clear();
    }

    fn release_all(&mut self) {
        self.released.extend(self.held.drain());
    }
}
```

## Le problème du pas fixe

C'est le point délicat de cette fiche. Une touche pressée produit un seul événement, mais une frame peut contenir zéro, un ou plusieurs pas de simulation.

| Cas | Si on efface les fronts à chaque frame | Si on les efface à chaque pas |
| --- | --- | --- |
| Frame sans aucun pas | L'appui est perdu : le joueur ne saute pas | L'appui attend le pas suivant |
| Frame avec deux pas | L'appui est vu deux fois : double saut | Vu une seule fois |

D'où `end_step` à la fin de **chaque pas**, et pas de chaque frame. C'est aussi la conclusion de [cet article](https://jakubtomsu.github.io/posts/input_in_fixed_timestep).

Ce qui tourne une fois par frame, comme la caméra, a le problème inverse : ses fronts auraient déjà été effacés. La solution est une seconde instance d'`Input`, alimentée par les mêmes événements et vidée en fin de frame. Deux types différents évitent de se tromper, par exemple `StepInput` et `FrameInput` autour du même `Input`.

## La souris

- **Tourner la caméra** : `DeviceEvent::MouseMotion`, le mouvement brut. `CursorMoved` s'arrête au bord de l'écran et subit l'accélération de Windows.
- **Cliquer dans une interface** : `CursorMoved`, en pixels.
- **Capturer le curseur** : `Window::set_cursor_grab` avec `CursorGrabMode::Locked`, et `Confined` en secours, car tous les systèmes n'acceptent pas les deux. Toujours prévoir une touche pour le libérer.
- **Pas de `delta_time` sur la souris.** Son déplacement est déjà une distance. Le multiplier par la durée de la frame rend la caméra plus lente quand le jeu va plus vite. C'est une erreur très courante.

## Qui reçoit l'événement ?

Un clic sur un panneau imgui ne doit pas tirer dans le jeu. Chaque événement passe donc d'abord par imgui :

1. imgui reçoit tout, toujours.
2. S'il veut la souris ou le clavier, le jeu ne reçoit pas les **appuis**.
3. Les **relâchements** vont toujours au jeu. Sinon, une touche enfoncée dans le jeu puis relâchée au-dessus d'un panneau reste coincée.

## Actions

Un type par jeu, défini dans `alpha` et pas dans core :

- une énumération `Action`, avec `MoveForward`, `Jump`, etc. ;
- une table `HashMap<Action, Vec<Binding>>`, où `Binding` est une touche, un bouton de souris ou un axe ;
- les actions à deux sens (avancer et reculer) donnent un `f32` de -1 à 1, ce qui prépare la manette.

La manette viendra avec le crate `gilrs`, qui a sa propre file d'événements. Elle remplit la même structure, donc le jeu n'en sait rien.

## Pièges

- **Alt+Tab.** La fenêtre perd le focus, et le relâchement d'Alt part ailleurs. Sans `release_all`, la touche reste enfoncée.
- **`KeyCode` et disposition du clavier.** `KeyCode::KeyW` désigne une place, celle du Z sur un clavier AZERTY. C'est ce qu'il faut pour se déplacer. Pour un raccourci comme Ctrl+Z, ou pour afficher le nom d'une touche, utiliser `event.logical_key`.
- **Lire les événements dans les systèmes.** Un système qui consomme directement les événements winit devient impossible à tester. Un système qui lit `Input` se teste en trois lignes.

## Fini quand

- **Tests** : appui vu une seule fois, répétition ignorée, perte de focus, frame sans pas.
- **Exemple `1003`** : un cube et une caméra libre, avec capture de la souris.
