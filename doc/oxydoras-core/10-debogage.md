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

Un panneau ne voit que la `SceneView`, et ne peut pas la modifier. Il envoie une commande dans un `command_channel`, que l'état lit à la frame suivante :

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::rendering::debug::{CommandReader, CommandSender, Ui};
use oxydoras_core::scene::SceneView;

/// Tout ce que les panneaux peuvent demander.
#[derive(Debug)] // pour les traces
enum LevelCommand {
    SetExposure(f32),
}

/// À donner à `GuiPass::new`.
fn panels(commands: CommandSender<LevelCommand>) -> impl FnMut(&Ui, &SceneView) {
    move |ui, view| {
        ui.window("Niveau").build(|| {
            let mut exposure = view.tone_mapping.exposure; // une copie
            if ui.slider("exposition", &mut exposure, -4.0, 4.0) {
                commands.send(LevelCommand::SetExposure(exposure));
            }
        });
    }
}

struct Level {
    commands: CommandReader<LevelCommand>,
    exposure: f32,
}

impl GameState for Level {
    fn input(&mut self, _frame: &FrameContext, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        for command in self.commands.read() {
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

Le canal se crée dans `main`, avec `command_channel()` : un bout pour le `Renderer`, l'autre pour l'état.

### Montrer une valeur du jeu

La `SceneView` ne contient que ce qui se dessine. Pour afficher un score ou un nombre de vies, le jeu l'envoie dans un `value_channel` :

```rust
use oxydoras_core::rendering::debug::{Ui, ValueReader, value_channel};
use oxydoras_core::scene::SceneView;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Hud {
    score: u32,
}

fn panels(mut hud: ValueReader<Hud>) -> impl FnMut(&Ui, &SceneView) {
    move |ui, _| {
        let hud = hud.latest(); // à chaque frame, même si le panneau est caché
        ui.window("Partie").build(|| ui.text(format!("Score : {}", hud.score)));
    }
}

// Dans `main`, avec la valeur affichée avant le premier envoi.
let (sender, reader) = value_channel(Hud::default());
let build_gui = panels(reader); // pour `GuiPass::new`
// Dans `update`, à chaque pas. Chaque état du jeu peut garder une copie de `sender`.
sender.send(Hud { score: 10 });
```

| Canal | Sens | Ce qui compte |
| --- | --- | --- |
| `value_channel` | jeu vers panneaux | La dernière valeur envoyée |
| `command_channel` | panneaux vers jeu | Toutes les commandes, dans l'ordre |

### Suivre les échanges

Ces deux canaux laissent des traces, au niveau `debug` et sous le nom `gui` :

```text
DEBUG gui: interface -> jeu : SetExposure(1.5)
DEBUG gui: reçu par le jeu : SetExposure(1.5)
DEBUG gui: jeu -> interface : Hud { score: 10 }
```

- Une valeur n'est écrite que quand elle change, même si le jeu l'envoie 60 fois par seconde.
- Une commande envoyée mais jamais reçue : l'état en haut de la pile ne lit pas le canal.

`tracing_subscriber::fmt().init()` ne montre rien sous le niveau `info`. Il faut un filtre, comme dans l'exemple [`1017_gui_channels`](../../oxydoras-example/examples/1017_gui_channels/main.rs).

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

### L'ouvrir avec F1

`StatsPanel` ouvre et ferme cette fenêtre avec F1, en haut à droite. Garde-le dans tes panneaux, et appelle `show` à chaque frame, même quand elle est fermée : c'est là que la touche est lue.

```rust
use oxydoras_core::rendering::debug::{StatsPanel, Ui};
use oxydoras_core::scene::SceneView;

/// À donner à `GuiPass::new`.
fn panels() -> impl FnMut(&Ui, &SceneView) {
    let mut stats = StatsPanel::default(); // ou `StatsPanel::opened()`
    move |ui, view| stats.show(ui, view)
}
```

Un `Renderer` sans render graph n'a ni mesures sur le GPU, ni `GuiPass`. `StatsOverlay` lui ajoute les deux, sans rien y changer :

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::StatsOverlay;
use oxydoras_core::rendering::{RenderContext, Renderer};

/// À donner à `Application::new`, à la place de `renderer`.
fn with_stats(context: &RenderContext, renderer: impl Renderer + 'static) -> Result<Box<dyn Renderer>, GameError> {
    Ok(Box::new(StatsOverlay::new(context, renderer)?))
}
```

Son travail s'appelle alors `rendu::commandes` sur le CPU, et `scène` sur le GPU. Ne l'ajoute pas à un `Renderer` qui a déjà une `GuiPass` : Dear ImGui n'accepte qu'une interface à la fois.

Tous les [exemples](../../oxydoras-example/README.md) de core qui ont une fenêtre s'en servent.

### Mesurer juste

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

Pour une lumière, il règle la couleur, l'intensité, la portée et le cône, en degrés : le premier nombre est l'angle où la lumière commence à faiblir, le second le bord. Rien n'est enregistré : recopie les valeurs qui te plaisent dans ton [fichier de scène](05-scene.md#scenefile), qui a les mêmes unités.

![L'inspecteur et l'animation d'un personnage, dans l'exemple 1032](images/animation-inspector.png)

Sur la racine d'un [modèle animé](13-modeles.md#les-animations), il permet de choisir l'animation, de la ralentir et de la figer. En pause, faire glisser « instant » la montre image par image.

Il ne montre que les composants du moteur. Si un système change la même valeur à chaque pas, c'est lui qui gagne. L'exemple [`1014_scene_inspector`](../../oxydoras-example/examples/1014_scene_inspector/main.rs) est complet, et [`1020_night_scene`](../../oxydoras-example/examples/1020_night_scene/main.rs) a des lumières à régler. Dans [`1032_character`](../../oxydoras-example/examples/1032_character/main.rs), un personnage attend qu'on change son animation.

## Suivre un chargement

`loading_window` montre l'avancement du [chargement](06-ressources.md#le-chargement) en cours, et chaque ressource en route, la plus pressée d'abord, avec sa [priorité](06-ressources.md#les-priorités) et son état. L'état du jeu envoie `assets.loading_report()` à chaque frame dans un `value_channel`, et le panneau l'affiche :

```rust
use oxydoras_core::rendering::asset::LoadingReport;
use oxydoras_core::rendering::debug::{Ui, ValueReader, loading_window};
use oxydoras_core::scene::SceneView;

fn panels(mut loading: ValueReader<LoadingReport>) -> impl FnMut(&Ui, &SceneView) {
    move |ui, _view| loading_window(ui, loading.latest())
}
```

L'exemple [`1025_streaming`](../../oxydoras-example/examples/1025_streaming/main.rs) est complet, et [`1026_endless_world`](../../oxydoras-example/examples/1026_endless_world/main.rs) montre aussi les lectures en cours. [`1027_level`](../../oxydoras-example/examples/1027_level/main.rs) les montre pièce par pièce.

## Couper des passes

`passes_window` affiche une case par passe du render graph, avec son temps sur le GPU. C'est la façon la plus rapide de voir ce qu'un [effet](09-effets.md) apporte, et ce qu'il coûte.

```rust
use std::collections::BTreeSet;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::debug::{CommandSender, passes_window};
use oxydoras_core::rendering::RenderContext;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::GuiPass;

/// L'état reçoit les noms, et les met dans `view.disabled_passes`.
fn add_switches(context: &RenderContext, graph: &mut RenderGraph, disabled_passes: CommandSender<BTreeSet<String>>) -> Result<(), GameError> {
    // Demandés avant d'ajouter l'interface : elle ne pourra pas se couper elle-même.
    let names = graph.pass_names();
    let switches = GuiPass::new(context, graph.window(), move |ui, view| {
        if let Some(disabled) = passes_window(ui, view, &names) {
            disabled_passes.send(disabled);
        }
    })?;
    graph.add_pass(switches)?;
    Ok(())
}
```

## Voir aussi

- Exemples [`1012_debug_gui`](../../oxydoras-example/examples/1012_debug_gui/main.rs), [`1013_stats`](../../oxydoras-example/examples/1013_stats/main.rs), [`1014_scene_inspector`](../../oxydoras-example/examples/1014_scene_inspector/main.rs), [`1015_pass_switches`](../../oxydoras-example/examples/1015_pass_switches/main.rs), [`1017_gui_channels`](../../oxydoras-example/examples/1017_gui_channels/main.rs), et [`1025_streaming`](../../oxydoras-example/examples/1025_streaming/main.rs) pour suivre un chargement.
- Tests [`022_debug_gui.rs`](../../oxydoras-core/tests/022_debug_gui.rs), [`023_stats.rs`](../../oxydoras-core/tests/023_stats.rs), [`024_scene_inspector.rs`](../../oxydoras-core/tests/024_scene_inspector.rs), [`025_pass_switches.rs`](../../oxydoras-core/tests/025_pass_switches.rs), [`027_gui_channels.rs`](../../oxydoras-core/tests/027_gui_channels.rs), [`038_stats_with_f1.rs`](../../oxydoras-core/tests/038_stats_with_f1.rs).
