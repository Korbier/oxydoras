# 08. Render graph

[Sommaire](README.md) · Précédent : [Rendu](07-rendu.md) · Suivant : [Effets](09-effets.md)

Une image se fabrique souvent en plusieurs étapes : dessiner la scène, corriger les couleurs, poser l'interface par-dessus. Chaque étape est une **passe**. Le render graph les enchaîne.

```mermaid
flowchart LR
    scene["ScenePass"] -->|"image « scène »"| tone["tone mapping"]
    tone -->|fenêtre| gui["GuiPass"]
    gui --> window["fenêtre"]
```

Chaque passe dit ce qu'elle lit et ce qu'elle écrit. Le graphe en déduit le reste :

- il crée les images intermédiaires, et les recrée quand la fenêtre change de taille ;
- il efface une image avant sa première écriture ;
- il fait attendre une passe quand elle lit le travail d'une autre ;
- il ouvre et ferme le dessin, et règle le viewport ;
- il mesure le temps de chaque passe.

**Il ne trie pas les passes** : elles s'exécutent dans l'ordre où tu les ajoutes.

## Construire le graphe

Une fois, au démarrage :

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::graph::{GraphImage, Pass, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;
use oxydoras_core::rendering::{HDR_FORMAT, RenderContext};

/// `create_scene_pass` crée la passe du jeu, qui dessine les objets dans les deux images reçues.
fn build_graph<P: Pass + 'static>(context: &RenderContext, create_scene_pass: impl FnOnce(GraphImage, GraphImage) -> P) -> Result<RenderGraph, GameError> {
    let mut graph = RenderGraph::new(context);
    let (window, depth) = (graph.window(), graph.depth());
    let scene = graph.create_image("scène", HDR_FORMAT);
    graph.set_background(scene, [0.1, 0.2, 0.4, 1.0]);

    graph.add_pass(create_scene_pass(scene, depth))?;
    graph.add_pass(FullScreenPass::tone_mapping(context, scene, window)?)?;
    Ok(graph)
}
```

Puis, dans `Renderer::render`, `graph.execute(frame, &shared)`. `shared` est ce que les passes se partagent, d'un type choisi par le jeu : voir [Un Renderer habituel](07-rendu.md#un-renderer-habituel).

## Les images

Un `GraphImage` désigne une image sans la contenir. Il y en a quatre sortes :

| Image | Vient de | Se lit dans un shader ? |
| --- | --- | --- |
| La fenêtre | `graph.window()` | Non |
| La profondeur du moteur | `graph.depth()` | Non |
| Une image à toi | `graph.create_image(nom, format)` | Oui |
| Une image plus petite | `graph.create_reduced_image(nom, format, diviseur)` | Oui |

Le format se choisit selon ce que l'image contient :

| Format | Pour | Par pixel |
| --- | --- | --- |
| `HDR_FORMAT` | Une scène où la lumière peut dépasser 1 | 8 octets |
| `VK_FORMAT_R8G8B8A8_SRGB` | Une image prête pour l'écran, entre deux effets | 4 octets |
| `context.depth_format` | Une profondeur qu'une autre passe lira | 4 octets |

Évite `VK_FORMAT_R8G8B8A8_UNORM` pour des couleurs : les tons sombres y perdent leurs nuances.

Toutes ont la taille de la fenêtre, sauf les images réduites. Avec un diviseur de 2, une image est deux fois moins large et deux fois moins haute : quatre fois moins de pixels à calculer. Parfait pour ce qui est flou de toute façon, comme un halo. Le graphe règle le viewport à sa taille, mais `RenderFrame::size` reste celle de la fenêtre. Une passe ne peut pas écrire des images de tailles différentes.

Leur contenu ne dure qu'une frame. Une passe ne peut pas lire l'image qu'elle écrit : pour enchaîner deux effets, il faut une image entre les deux.

## Écrire une passe

Une passe est un objet qui implémente `Pass`. Elle possède son pipeline et déclare ses images :

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame};
use oxydoras_ext_vulkan::toolkit::pipeline::Pipeline;

struct TrianglePass {
    /// Créé avec `color.format()`.
    pipeline: Pipeline,
    color: GraphImage,
}

/// `<S>` : elle accepte n'importe quel type partagé, donc elle marche dans tous les jeux.
impl<S> Pass<S> for TrianglePass {
    fn name(&self) -> &str {
        "triangle"
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.color]
    }

    fn record(&mut self, PassFrame { frame, .. }: &PassFrame, _shared: &S) -> Result<(), GameError> {
        frame.commands.bind_graphic_pipeline(&self.pipeline);
        frame.commands.draw(3, 1, 0, 0);
        Ok(())
    }
}
```

| Fonction | À y mettre |
| --- | --- |
| `name` | Son nom, dans les mesures de temps, les erreurs et `disabled_passes` |
| `reads` | Les images que ses shaders lisent. Aucune par défaut |
| `writes` | Les images où elle dessine : des couleurs, et une profondeur au plus |
| `prepare` | Ce que Vulkan interdit pendant le dessin, comme une copie vers le GPU |
| `record` | Le dessin. `begin_rendering` est déjà appelé |

- Une image lue s'obtient avec `pass.image(id)`, **à redemander à chaque frame** : elle change avec la fenêtre.
- Plusieurs passes peuvent écrire la même image. La première l'efface, les suivantes dessinent par-dessus.
- Le pipeline doit avoir les formats des images de `writes`, profondeur comprise. Prends-les dans `GraphImage::format`, jamais en dur.
- Si la passe a besoin des ressources du jeu, elle cite leur type : `impl Pass<Resources> for ScenePass`.

Pour un effet sur toute l'image, n'écris pas de passe : [`FullScreenPass`](09-effets.md#écrire-ton-effet) suffit.

## Couper une passe

Le jeu met le nom d'une passe dans `SceneView::disabled_passes`, et le graphe la saute :

- **un effet**, qui transforme une image en une autre, est remplacé par une copie. Les passes suivantes trouvent toujours une image à lire ;
- **une autre passe** ne dessine rien. Si elle était la première à écrire son image, il y reste la couleur de fond.

```rust
use oxydoras_core::scene::SceneView;

/// Dans `GameState::build_view`.
fn choose_effects(view: &mut SceneView, old_photo: bool) {
    if !old_photo {
        view.disabled_passes.insert("vieille photo".to_string());
    }
}
```

Deux limites : une passe coupée garde ses images en mémoire, et sa copie prend encore un peu de temps. Un effet dont tu ne te sers jamais n'a pas à être dans le graphe.

La fenêtre [`passes_window`](10-debogage.md#couper-des-passes) fait la même chose avec des cases à cocher.

## Les refus

`add_pass` renvoie `CoreError::RenderGraphInvalid` pour un graphe qui ne peut pas marcher. Le message nomme la passe et l'image.

| Message | Correction |
| --- | --- |
| « elle n'écrit aucune image » | Citer au moins une image dans `writes` |
| « elle lit l'image …, qu'aucune passe précédente n'écrit » | Ajouter les passes dans l'ordre |
| « elle lit et écrit l'image … à la fois » | Créer une image entre les deux |
| « l'image … du moteur ne peut pas être lue » | Dessiner dans une image créée par `create_image` |
| « elle écrit deux fois la même image » | La citer une seule fois dans `writes` |
| « elle écrit plusieurs profondeurs » | N'en garder qu'une |
| « elle écrit des images de tailles différentes » | Donner le même diviseur à toutes |
| « aucune passe n'écrit dans la fenêtre » (à l'exécution) | La dernière passe doit écrire `graph.window()` |

## Voir aussi

- Exemples [`1010_render_graph`](../../oxydoras-example/examples/1010_render_graph/renderer.rs), [`1015_pass_switches`](../../oxydoras-example/examples/1015_pass_switches/renderer.rs).
- Tests [`020_render_graph.rs`](../../oxydoras-core/tests/020_render_graph.rs), [`025_pass_switches.rs`](../../oxydoras-core/tests/025_pass_switches.rs).
