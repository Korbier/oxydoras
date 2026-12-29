# 01. Structure du projet

[Sommaire](README.md) · Suivant : [À savoir](02-a-savoir.md)

## La place de core

```mermaid
flowchart TD
    game["ton jeu<br/>oxydoras-alpha, oxydoras-example"] --> core
    game --> ecs["bevy_ecs<br/>entités et systèmes"]
    core["oxydoras-core<br/>le moteur"] --> ecs
    core --> vulkan["oxydoras-ext-vulkan<br/>accès à Vulkan"]
    core --> strudel["oxydoras-ext-strudel<br/>calcul de la musique et des bruitages"]
    core --> cpal["cpal<br/>carte son"]
    core --> winit["winit<br/>fenêtre et événements"]
    core --> gltf["gltf et image<br/>modèles et images"]
    core --> imgui["dear-imgui-rs<br/>panneaux de débogage"]
    game -. "pour son Renderer" .-> vulkan
```

`oxydoras-core` ne connaît ni les règles de ton jeu, ni ce qu'il veut dessiner. Le jeu lui donne deux objets, et le moteur les appelle au bon moment :

- un **`GameState`** : ce que fait le jeu ;
- un **`Renderer`** : ce qu'il dessine.

## Le trajet d'une frame

```mermaid
flowchart LR
    input["1. input<br/>lire les entrées"] --> update["2. update<br/>simuler, 0 à 5 fois"]
    update --> view["3. build_view<br/>remplir la SceneView"]
    view --> render["4. render<br/>enregistrer le dessin"]
    render --> wait["5. attendre le GPU"]
    wait --> input
```

Les étapes 1 à 3 sont dans ton `GameState`, l'étape 4 dans ton `Renderer`. La **`SceneView`** est le seul lien entre les deux : une photo de ce qu'il y a à montrer, recopiée à chaque frame.

L'attente du GPU vient en dernier exprès. Les événements arrivent entre deux frames : l'étape 1 lit donc toujours les plus récents.

## Les modules

Chaque domaine a son module à la racine de `core`. Un nouveau fichier va dans l'un d'eux, jamais à côté.

| Module | Rôle | Page |
| --- | --- | --- |
| **`application`** | La fenêtre et la boucle | [03](03-demarrage.md) |
| `application::config` | Les réglages, lus dans un fichier TOML | [03](03-demarrage.md#engineconfig) |
| `application::game_state` | La pile d'états du jeu | [04](04-boucle-et-etats.md) |
| `application::frame_clock` | L'horloge à pas fixe | [04](04-boucle-et-etats.md#le-pas-fixe) |
| `application::stats` | Les mesures de temps | [10](10-debogage.md#les-mesures-de-temps) |
| **`input`** | Le clavier et la souris | [04](04-boucle-et-etats.md#les-entrées) |
| **`scene`** | Les entités, les caméras, les modèles, et la `SceneView` | [05](05-scene.md), [13](13-modeles.md) |
| **`rendering`** | Ce que le GPU reçoit et dessine | [07](07-rendu.md) |
| `rendering::mesh` | Les formes, côté CPU | [06](06-ressources.md#mesh) |
| `rendering::asset` | Ce que le jeu envoie au GPU, désigné par des handles | [06](06-ressources.md) |
| `rendering::graph` | L'enchaînement des passes | [08](08-render-graph.md) |
| `rendering::passes` | Les passes fournies : effets et interface | [09](09-effets.md), [14](14-galerie-effets.md), [10](10-debogage.md) |
| `rendering::debug` | Les fenêtres de débogage prêtes à l'emploi | [10](10-debogage.md) |
| **`audio`** | La carte son, le mélange, la musique et les bruitages | [12](12-audio.md) |
| **`error`** | `CoreError` et `ErrorReport` | [11](11-erreurs.md) |

## Les répertoires

```text
oxydoras-core/
├── Cargo.toml
├── shaders/                  lighting.glsl, material.glsl, skinning.glsl et surface.glsl, à inclure dans les shaders du jeu
├── src/
│   ├── lib.rs
│   ├── documentation.rs      fait compiler les exemples de ces pages par cargo test
│   ├── error.rs
│   ├── application/          Application, et Engine qui déroule une frame
│   │   ├── config/           EngineConfig, WindowConfig, RendererConfig
│   │   ├── frame_clock.rs
│   │   ├── game_state/       GameState, GameStateManager, GameStateCommands
│   │   └── stats/            StatService, Stats
│   ├── audio/                Audio, Music, Sound
│   ├── input/                Input, InputView
│   ├── scene/                Scene, Transform, Light, Camera, SceneFile, Model, LoadingGroup, SceneView
│   └── rendering/            Renderer
│       ├── mesh/             Mesh, Shape
│       ├── asset/            Assets, Handle, Texture, Material, Priority, et le thread de chargement
│       ├── frame/            Presenter, FrameArena : ce qui sert le temps d'une frame
│       ├── gpu/              GpuMeshes, GpuTextures, GpuMaterials, SortedObjects, Staging, push_lighting
│       ├── graph/            RenderGraph, Pass, GraphImage
│       ├── passes/           FullScreenPass, GuiPass
│       │   ├── effects/      les effets prêts à l'emploi
│       │   └── shaders/      leur code GLSL, et les .spv inclus dans le programme
│       └── debug/            SceneInspector, StatsPanel, StatsOverlay, stats_window, loading_window, passes_window, et les canaux
└── tests/                    numérotés du plus simple au plus évolué
```

## Ajouter une fonctionnalité

1. **Le code**, dans le module concerné. Ce qui sert à plusieurs jeux va dans core, le reste dans le jeu. Pour un effet, suis [Ajouter un effet au moteur](09-effets.md#ajouter-un-effet-au-moteur).
2. **Un test** dans `oxydoras-core/tests`, avec le numéro suivant.
3. **Un exemple** dans `oxydoras-example`, si la fonctionnalité se voit.
4. **Cette documentation** : une section avec un exemple, et une ligne dans [Trouver un objet](README.md#trouver-un-objet).

Le code est en anglais, les commentaires et la documentation en français. Les fichiers à toucher selon ce que tu ajoutes, les vérifications et les autres règles sont dans [Développer le moteur](../developper-le-moteur.md).
