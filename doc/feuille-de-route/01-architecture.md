# 01. Architecture

[Sommaire](README.md) · Suivant : [Fenêtre et game loop](02-fenetre-et-game-loop.md)

## But

Poser les frontières avant d'écrire : qui dépend de qui, quel thread fait quoi, où vont les erreurs et les tests.

## Ce qu'on a déjà

- [`toolkit`](../../oxydoras-ext-vulkan/src/toolkit/mod.rs) : `Context`, `SwapChain`, `Buffer`, `Image`, `Pipeline`, `DescriptorSet`, `CommandBuffer`, `Queue`.
- Des objets qui se détruisent seuls et gardent leurs parents en vie. Il reste **une seule règle à la charge de core** : attendre que le GPU ait fini avant de laisser partir un objet.
- Des handles Vulkan ni `Send` ni `Sync` : le compilateur interdit de les envoyer dans un autre thread.
- L'exemple [`2001_triangle_toolkit`](../../oxydoras-example/examples/2001_triangle_toolkit/renderer.rs), dont le `Renderer` est le brouillon de celui de core.

## Les crates

```mermaid
flowchart TD
    alpha["alpha : le jeu"] --> core["oxydoras-core : le moteur"]
    example["oxydoras-example"] --> core
    example --> vulkan
    core --> vulkan["oxydoras-ext-vulkan : toolkit"]
    vulkan --> vma["oxydoras-ext-vma"]
```

Un seul crate `oxydoras-core` pour commencer, découpé en modules. Le couper en plusieurs crates se fait bien plus tard, si la compilation devient lente. L'inverse, fusionner, est plus pénible.

```text
oxydoras-core/src/
  config/     réglages, lus dans un fichier TOML               (serde, toml)
  app/        fenêtre, game loop, Engine                       (winit)
  input/      état des entrées, actions                        (winit pour les noms de touches)
  scene/      composants, hiérarchie, caméra, lumières         (bevy_ecs)
  snapshot/   ce que la simulation donne au rendu              (ni l'un ni l'autre)
  asset/      handles, lecture de fichiers, thread de chargement
  render/     Renderer, frames, graphe, passes, matériaux      (oxydoras-ext-vulkan)
  gui/        imgui
  error.rs
```

**Rangé autrement depuis le 27 décembre 2026.** Un répertoire par domaine, à la demande de Stéphane : `render`, `asset`, `mesh` et `gui` sont dans `rendering/` (`gui` y devient `debug`), et `config`, la boucle, les états et les mesures dans `application/`. La [structure à jour](../oxydoras-core/01-structure.md) est dans la documentation.

**La règle qui compte :** `render` n'importe jamais `scene`, et `scene` n'importe jamais `render`. Les deux connaissent `snapshot` et les handles d'`asset`. Une vérification simple : `use bevy_ecs` ne doit apparaître nulle part dans `render/`, ni `use oxydoras_ext_vulkan` hors de `render/`, `asset/` et `gui/`.

`core` ne voit que `toolkit` : les wrappers sont privés hors d'`oxydoras-ext-vulkan`, et les types de Vulkan viennent de `toolkit::vk`. La CI doit donc compiler `core` seul : ajouter `-p oxydoras-core` à l'étape « Vérifier sans l'accès aux wrappers ».

`asset` a besoin d'`oxydoras_ext_vulkan` pour une seule chose, nommer les formats (`VkFormat`). C'est une simple valeur, qui passe d'un thread à l'autre.

## Setup et cleanup

Ton code actuel crée les structures d'abord et les objets Vulkan ensuite. Avec le RAII de toolkit, ce découpage n'est plus utile :

| Avant | Maintenant |
| --- | --- |
| `Renderer::default()`, puis `setup()` | `Renderer::new(device, &description)?`, prêt ou en erreur |
| `cleanup()` dans le bon ordre | `Drop`, l'ordre est garanti par les `Arc` |
| Des `Option<Pipeline>` à vérifier partout | Une seule `Option`, celle d'`Engine` : la fenêtre n'existe pas encore au démarrage |

Il reste un `Drop` à écrire à la main, dans `Renderer` : attendre le GPU avec `wait_idle`, comme dans l'exemple `2001`. Si tu portes un module existant, commence par ses `Option` : chacune cache en général une étape de `setup`.

## Les threads

```mermaid
flowchart LR
    subgraph main["Thread principal"]
        events["événements winit"] --> sim["simulation"] --> snap["snapshot"] --> draw["rendu, Vulkan"]
    end
    subgraph loader["Thread de chargement"]
        read["lecture, décodage, mipmaps"]
    end
    draw -- "chemin + handle" --> read
    read -- "octets prêts" --> draw
```

- **Thread principal.** winit l'impose pour la fenêtre. Au début, il fait aussi la simulation et le rendu.
- **Thread de chargement.** Il lit et décode, sans jamais toucher à Vulkan. Le type `Send` le garantit.
- **Thread de rendu, plus tard.** Le jour où la simulation et le rendu ne tiennent plus ensemble dans une frame. Le snapshot est `Send` et le renderer ne lit rien d'autre : il suffira de le créer dans son thread. La [fiche 15](15-ensuite.md#thread-de-rendu) détaille ce passage.

Ne le fais pas d'emblée. Un seul thread donne des piles d'appels lisibles et un ordre toujours identique. Et sur un GPU intégré, la limite sera presque toujours le GPU, pas le thread.

## Les erreurs

Un type par crate, comme `VkError` :

- `CoreError` contient `VkError`, les erreurs de fichier et les erreurs de glTF. `From<VkError>` permet le `?`.
- **Trois familles à distinguer**, car on n'y réagit pas pareil :

| Famille | Exemple | Réaction |
| --- | --- | --- |
| Fatale | Device perdu, pas de GPU compatible | Remonter jusqu'à `main` et arrêter |
| Attendue | Fenêtre réduite, swapchain dépassé | Traitée dans le renderer, ne sort pas |
| Contenu | Texture illisible, glTF cassé | `tracing::error!`, substitut visible, le moteur continue |

La troisième est la plus importante pour le confort : une texture manquante doit donner un damier rose, pas un plantage.

## Les tests

- **Logique pure** (horloge, entrées, hiérarchie, culling du graphe, animation) : des tests unitaires ordinaires, sans GPU. C'est la majorité du code de core, d'où l'intérêt de la garder séparée de Vulkan.
- **Rendu** : hors écran avec lavapipe, comme dans toolkit. Cela demande que `Renderer` n'exige pas de fenêtre, voir la [fiche 06](06-renderer.md#dessiner-sans-fenêtre).
- `oxydoras-core/tests/` reprend la numérotation à `000`, avec son propre README. Ceux d'`oxydoras-example` ont un numéro par module : à partir de `1000` pour core, `2000` pour vulkan et `3000` pour music.

## Pièges

- **Un module `utils` ou `common`** finit par tout relier à tout. Mieux vaut un peu de répétition.
- **Un trait `Renderer` « au cas où »** pour changer d'API graphique. Le projet est un moteur Vulkan : l'abstraction, c'est toolkit.
- **Un système de plugins** à la Bevy. Avec une seule application, `alpha`, des appels de fonctions explicites se lisent mieux.

## Fini quand

- `cargo run -p oxydoras-example --example 1002_...` affiche le triangle par `oxydoras-core`.
- L'exemple ne contient plus aucun type Vulkan, sauf dans la description de ce qu'il dessine.
- La CI et les commandes du README à la racine couvrent le nouveau crate.
