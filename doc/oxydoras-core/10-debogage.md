# 10. Outils de débogage

[Sommaire](README.md) · Précédent : [Effets](09-effets.md) · Suivant : [Erreurs et dépannage](11-erreurs.md)

Des panneaux pour observer et régler le jeu pendant qu'il tourne. Ils viennent de [Dear ImGui](https://github.com/ocornut/imgui), par le crate `dear-imgui-rs`. Ce n'est pas l'interface du joueur.

## GuiPass

C'est une passe comme une autre, **la dernière du graphe**. Tu lui donnes une fonction, appelée à chaque frame, qui décrit les panneaux :

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::stats_window;
use oxydoras_core::rendering::RenderContext;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::GuiPass;

/// Après toutes les autres passes.
fn add_gui(context: &RenderContext, graph: &mut RenderGraph) -> Result<(), GameError> {
    let panels = GuiPass::new(context, graph.window(), |ui, view| {
        stats_window(ui, &view.frame.stats);
        ui.window("Scène").build(|| ui.text(format!("{} objets", view.objects.len())));
    })?;
    graph.add_pass(panels)?;
    Ok(())
}
```

**Comment elle marche.** Dear ImGui ne dessine rien lui-même : à partir des panneaux, il donne une liste de triangles et une texture qui contient les lettres. La passe les copie dans l'arène de la frame, puis les dessine par-dessus l'image, avec leur transparence. Ses couleurs sont déjà celles de l'écran, d'où sa place après le tone mapping.

`oxydoras_core::rendering::debug::imgui` donne accès à tout Dear ImGui : curseurs, tableaux, couleurs. La place des panneaux n'est pas gardée d'un lancement à l'autre.

### Changer le jeu depuis un panneau

Un panneau ne voit que la `SceneView`, et ne peut pas la modifier. Il envoie une commande dans un canal, que l'état lit à la frame suivante :

```rust
use std::sync::mpsc::{Receiver, Sender};
use oxydoras_core::error::GameError;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::rendering::debug::Ui;
use oxydoras_core::scene::SceneView;

/// Tout ce que les panneaux peuvent demander.
enum LevelCommand {
    SetExposure(f32),
}

/// À donner à `GuiPass::new`.
fn panels(commands: Sender<LevelCommand>) -> impl FnMut(&Ui, &SceneView) {
    move |ui, view| {
        ui.window("Niveau").build(|| {
            let mut exposure = view.tone_mapping.exposure; // une copie
            if ui.slider("exposition", &mut exposure, -4.0, 4.0) {
                // N'échoue que si le jeu se ferme.
                let _ = commands.send(LevelCommand::SetExposure(exposure));
            }
        });
    }
}

struct Level {
    commands: Receiver<LevelCommand>,
    exposure: f32,
}

impl GameState for Level {
    fn input(&mut self, _frame: &FrameContext, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        for command in self.commands.try_iter() {
            match command {
                LevelCommand::SetExposure(exposure) => self.exposure = exposure,
            }
        }
        Ok(())
    }

    fn build_view(&mut self, _interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.tone_mapping.exposure = self.exposure;
        Ok(())
    }
}
```

Le canal se crée dans `main`, avec `std::sync::mpsc::channel()` : un bout pour le `Renderer`, l'autre pour l'état.

### Partager la souris et le clavier

Le jeu reçoit aussi les clics faits sur un panneau : sans précaution, la caméra tourne pendant qu'on déplace un curseur. Le panneau peut prévenir l'état par le même canal, avec `ui.io().want_capture_mouse()` et `want_capture_keyboard()`. L'exemple [`1012_debug_gui`](../../oxydoras-example/examples/1012_debug_gui/panels.rs) le fait.

## Les mesures de temps

`stats_window` affiche où passe le temps d'une image : chaque étape sur le CPU, et chaque passe sur le GPU. Les résultats changent une fois par seconde, avec la moyenne et la pire image.

| Mesure du CPU | Contenu |
| --- | --- |
| `entrées` | `GameState::input` |
| `simulation` | Tous les `update` de l'image |
| `vue` | `GameState::build_view` |
| `rendu` | `Renderer::render` et l'envoi au GPU, avec une ligne par passe. Contient aussi `attente de l'écran` |
| `attente du GPU` | Le CPU n'a plus rien à faire |

**Lire le tableau.** Avec la vsync, une image à 60 Hz dure toujours 16,7 ms, attente comprise. Pour savoir ce qui limite, regarde où est l'attente, ou coupe la vsync :

- `attente du GPU` est grande et le total du GPU est proche de la durée de l'image : **le GPU limite**. Moins d'effets, une fenêtre plus petite, des shaders plus simples ;
- `simulation`, ou `rendu` sans compter `attente de l'écran`, prend presque toute l'image : **le CPU limite**.

Mesure avec `--release` : un programme de développement est bien plus lent.

Le jeu peut ajouter ses mesures. Un nom avec `::` range l'une sous l'autre :

```rust
use oxydoras_core::application::stats::StatService;

/// `stats` est une copie du service donné à `Application::with_stat_service`.
fn update_enemies(stats: &StatService) {
    let _timer = stats.scoped_timer("simulation::ennemis"); // mesure jusqu'à la fin de la fonction
    // ...
}
```

Écris bien `let _timer`, et non `let _` : ce dernier arrête la mesure tout de suite.

## L'inspecteur de scène

`SceneInspector` montre l'arbre des entités. Un clic sur l'une d'elles affiche ses composants, à modifier en faisant glisser les nombres. Trois branchements à faire :

1. dans les panneaux, garder un `SceneInspector` et envoyer ce que `show` renvoie ;
2. dans `build_view`, appeler `scene.list_entities(view)`, seulement quand l'inspecteur est ouvert, car tout est recopié ;
3. dans `input`, donner chaque changement reçu à `scene.apply(edit)`.

Il ne montre que les composants du moteur. Si un système change la même valeur à chaque pas, c'est lui qui gagne. L'exemple [`1014_scene_inspector`](../../oxydoras-example/examples/1014_scene_inspector/main.rs) est complet.

## Couper des passes

`passes_window` affiche une case par passe du render graph, avec son temps sur le GPU. C'est la façon la plus rapide de voir ce qu'un [effet](09-effets.md) apporte, et ce qu'il coûte.

```rust
use std::collections::BTreeSet;
use std::sync::mpsc::Sender;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::passes_window;
use oxydoras_core::rendering::RenderContext;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::GuiPass;

/// L'état reçoit les noms, et les met dans `view.disabled_passes`.
fn add_switches(context: &RenderContext, graph: &mut RenderGraph, disabled_passes: Sender<BTreeSet<String>>) -> Result<(), GameError> {
    // Demandés avant d'ajouter l'interface : elle ne pourra pas se couper elle-même.
    let names = graph.pass_names();
    let switches = GuiPass::new(context, graph.window(), move |ui, view| {
        if let Some(disabled) = passes_window(ui, view, &names) {
            let _ = disabled_passes.send(disabled);
        }
    })?;
    graph.add_pass(switches)?;
    Ok(())
}
```

## Voir aussi

- Exemples [`1012_debug_gui`](../../oxydoras-example/examples/1012_debug_gui/main.rs), [`1013_stats`](../../oxydoras-example/examples/1013_stats/main.rs), [`1014_scene_inspector`](../../oxydoras-example/examples/1014_scene_inspector/main.rs), [`1015_pass_switches`](../../oxydoras-example/examples/1015_pass_switches/main.rs).
- Tests [`022_debug_gui.rs`](../../oxydoras-core/tests/022_debug_gui.rs), [`023_stats.rs`](../../oxydoras-core/tests/023_stats.rs), [`024_scene_inspector.rs`](../../oxydoras-core/tests/024_scene_inspector.rs), [`025_pass_switches.rs`](../../oxydoras-core/tests/025_pass_switches.rs).
