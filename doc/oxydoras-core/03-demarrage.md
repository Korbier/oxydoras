# 03. Démarrage

[Sommaire](README.md) · Précédent : [À savoir](02-a-savoir.md) · Suivant : [Boucle, états et entrées](04-boucle-et-etats.md)

Cette page présente `Application` et `EngineConfig`. Pour construire un jeu entier pas à pas, suis plutôt [Ton premier jeu](../premier-jeu.md).

## Préparer son crate

Un jeu est un crate du workspace, à côté du moteur : `cargo new my-game --vcs none`, depuis la racine du dépôt. Ses dépendances :

```toml
[dependencies]
oxydoras-core = { path = "../oxydoras-core" }
oxydoras-ext-vulkan = { path = "../oxydoras-ext-vulkan" }        # pour écrire un Renderer
bevy_ecs.workspace = true                                # pour les composants et les systèmes du jeu
bytemuck = { version = "1", features = ["derive"] }      # pour envoyer ses propres types au GPU
tracing-subscriber = { version = "0.3", default-features = false, features = ["fmt", "tracing-log"] }
```

`bevy_ecs` doit avoir la même version que dans le moteur : c'est ce que garantit `workspace = true`.

## Un premier programme

Il ouvre une fenêtre bleu nuit, qu'Échap referme. Il n'a besoin d'aucun shader : sa seule passe ne dessine rien, et le graphe efface la fenêtre avec sa couleur de fond.

```rust,no_run
use oxydoras_core::application::Application;
use oxydoras_core::application::config::EngineConfig;
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame, RenderGraph};
use oxydoras_core::rendering::{RenderContext, RenderFrame, Renderer};

/// Ce que fait le jeu.
struct Level;

impl GameState for Level {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear(); // plus aucun état : le jeu s'arrête
        }
        Ok(())
    }
}

/// Une passe vide. Une vraie dessinerait dans `record`.
struct EmptyPass {
    target: GraphImage,
}

impl Pass for EmptyPass {
    fn name(&self) -> &str {
        "vide"
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.target]
    }

    fn record(&mut self, _frame: &PassFrame, _shared: &()) -> Result<(), GameError> {
        Ok(())
    }
}

/// Ce que le jeu dessine.
struct LevelRenderer {
    graph: RenderGraph,
}

impl LevelRenderer {
    fn new(context: &RenderContext) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        graph.set_background(window, [0.01, 0.01, 0.05, 1.0]);
        graph.add_pass(EmptyPass { target: window })?;
        Ok(Self { graph })
    }
}

impl Renderer for LevelRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.graph.execute(frame, &())
    }
}

fn main() -> Result<(), ErrorReport> {
    // Le moteur et les validation layers parlent avec `tracing` : ceci affiche leurs messages dans la console.
    tracing_subscriber::fmt().init();

    let config = EngineConfig::load_or_create("config.toml")?;
    Application::new(config, Box::new(Level), |context| Ok(Box::new(LevelRenderer::new(context)?))).run()?;
    Ok(())
}
```

**La suite** : pour dessiner de vrais objets, copie `renderer.rs`, `scene_pass.rs` et `shaders` de l'exemple [`1033_first_game`](../../oxydoras-example/examples/1033_first_game/main.rs). Il y a deux chemins à adapter, et le score à remplacer par ce que ton jeu affiche : le [tutoriel](../premier-jeu.md#2-copier-laffichage) le montre. Il ne reste ensuite qu'à remplir la [scène](05-scene.md).

## Application

`Application::new` reçoit trois choses : la configuration, le premier état, et une fonction qui crée le `Renderer`. Cette fonction est appelée plus tard, quand la fenêtre est ouverte et le GPU choisi, car le `Renderer` a besoin des deux.

`run` rend la main quand la fenêtre est fermée ou que la pile d'états est vide. À appeler dans le thread principal, une seule fois par programme.

- Fenêtre réduite, le jeu s'arrête. Il reprend sans compter le temps passé.
- À la fermeture, chaque état reçoit `on_exit`, même après une erreur.
- `with_stat_service` permet au jeu d'ajouter ses propres [mesures de temps](10-debogage.md#les-mesures-de-temps).

## EngineConfig

```toml
[window]
title = "Mon jeu"
width = 1920
height = 1080

[renderer]
enable_vsync = false
```

Un réglage absent prend sa valeur par défaut. Un nom inconnu est refusé : c'est presque toujours une faute de frappe.

| Réglage | Par défaut | Effet |
| --- | --- | --- |
| `window.title` | `"Oxydoras"` | |
| `window.width`, `window.height` | 1280, 720 | En pixels, sans la bordure |
| `window.maximized` | `false` | |
| `window.resizable` | `true` | |
| `renderer.enable_debugging` | `true`, ou `false` avec `--release` | Active les validation layers. Sans le SDK Vulkan, un avertissement, et le jeu continue |
| `renderer.enable_vsync` | `true` | Attend l'écran. `false` sert à mesurer la vitesse maximale |
| `renderer.enable_indirect_draw` | `true` | Dessine tous les objets avec une seule commande, si le GPU le permet. L'image doit être la même sans |
| `renderer.frames_in_flight` | 3 | De 1 à 4. Plus : plus fluide, mais plus de retard entre une action et son affichage |
| `renderer.upload_budget` | 8 | Ce qu'une frame peut envoyer au GPU, en Mio : voir [Le chargement](06-ressources.md#le-chargement) |

| Méthode | Fait |
| --- | --- |
| `load(path)` | Lit et vérifie |
| `load_or_create(path)` | Pareil, mais écrit un fichier par défaut s'il n'existe pas. Un fichier invalide n'est jamais remplacé |
| `save(path)` | Écrit tout, sans risque de fichier à moitié écrit. Les commentaires du fichier sont perdus |
| `validate()` | Vérifie une configuration construite dans le code. `Application::run` l'appelle |

Pour fixer les réglages dans le code, comme le font les exemples :

```rust
use oxydoras_core::application::config::{EngineConfig, WindowConfig};

let config = EngineConfig {
    window: WindowConfig { title: "Mon jeu".to_string(), width: 1920, height: 1080, ..Default::default() },
    ..Default::default()
};
```

## Voir aussi

- Exemple [`1002_triangle_core`](../../oxydoras-example/examples/1002_triangle_core/main.rs) : le plus petit programme qui dessine quelque chose.
- Test [`000_config.rs`](../../oxydoras-core/tests/000_config.rs).
