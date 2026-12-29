# 11. Erreurs et dépannage

[Sommaire](README.md) · Précédent : [Outils de débogage](10-debogage.md) · Suivant : [Audio](12-audio.md)

## Trois types

| Type | Qui s'en sert |
| --- | --- |
| `CoreError` | Le moteur. Une variante par problème |
| `GameError` | Ton `GameState` et ton `Renderer`. Accepte n'importe quelle erreur, donc `?` marche partout |
| `ErrorReport` | `main`. Affiche le message, puis chaque cause |

Une erreur renvoyée par un état ou par le `Renderer` arrête le jeu, et `Application::run` la rend. Un problème dont le jeu peut se remettre se traite donc sur place :

```rust
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::error::ErrorReport;
use oxydoras_core::scene::{Scene, SceneFile};
use tracing::warn;

/// Un fichier invalide ne ferme pas le jeu : la scène en cours reste là.
fn reload(scene: &mut Scene, assets: &Assets) {
    match SceneFile::load("level.toml") {
        Ok(file) => _ = file.spawn(scene.world_mut(), assets),
        Err(error) => warn!("{}", ErrorReport::from(error)),
    }
}
```

## CoreError

| Variante | Cause | Que faire |
| --- | --- | --- |
| `Vulkan` | Une erreur d'`oxydoras-ext-vulkan` | Voir [sa page](../oxydoras-ext-vulkan/09-erreurs.md) |
| `ConfigFileError` | Fichier illisible, ou dossier absent | La cause précise |
| `ConfigInvalidToml` | Faute de syntaxe, ou nom de réglage inconnu | La cause donne la ligne |
| `ConfigInvalidValue` | Une valeur hors limites | Le message donne les limites |
| `ConfigSerializeError` | La configuration ne se convertit pas en TOML | Ne devrait pas arriver |
| `MeshInvalid` | Aucun triangle, un nombre d'indices qui n'est pas un multiple de 3, ou un indice trop grand | Corriger le `Mesh` |
| `TextureInvalid` | Plus de 4096 pixels de côté, ou un nombre de pixels qui ne va pas avec la taille | Corriger la `Texture` |
| `TextureFileError` | Une image illisible ou absente | Le message donne le chemin |
| `TextureInvalidImage` | Ni un PNG, ni un JPEG, ou une image abîmée | Réexporter l'image |
| `AssetPanicked` | Une panique dans une fonction donnée à `declare`, ou dans la lecture d'un fichier. Seulement dans les journaux | Le message de la panique |
| `ModelFileError` | Un modèle, ou un fichier qu'il cite, est illisible ou absent | Le message donne le chemin |
| `ModelInvalidGltf`, `ModelInvalidContent` | Un modèle abîmé, ou qui demande une extension inconnue | La cause nomme le mesh ou le nœud. Souvent, réexporter depuis Blender suffit |
| `RenderGraphInvalid` | Un graphe qui ne peut pas marcher | Voir [Les refus](08-render-graph.md#les-refus) |
| `MusicFileError` | Morceau ou bruitage illisible, ou fichier absent | La cause précise |
| `MusicInvalid` | Une faute dans le morceau ou le bruitage | La cause donne la ligne et la colonne |
| `SceneFileError`, `SceneInvalidToml` | Fichier de scène illisible, ou TOML incorrect | La cause précise |
| `SceneInvalidContent` | Nom en double, parent inconnu, boucle de parents ou valeur impossible | La cause nomme l'entité |
| `SceneUnknownEntity` | `SpawnedScene::entity` avec un nom absent du fichier | Vérifier le nom |
| `Game` | Une erreur de ton code | La cause est ton erreur, telle quelle |
| `WindowCreationError`, `WindowEventLoopError` | Le système refuse la fenêtre, ou `run` est appelé deux fois | La cause précise |
| `WindowSystemNotSupported` | Le programme ne tourne pas sous Windows | Le moteur n'ouvre de fenêtre que sous Windows |

## Voir les messages

Le moteur, Vulkan et `bevy_ecs` écrivent dans les journaux. Sans `tracing_subscriber::fmt().init()` au début de `main`, rien ne s'affiche. La feature `tracing-log` est nécessaire pour ceux de `bevy_ecs`.

## Que faire quand…

### Rien ne s'affiche

Change d'abord la couleur de fond, avec `graph.set_background`. Si elle ne change pas à l'écran, la bonne image n'arrive pas à la fenêtre. Sinon, l'objet n'est pas dessiné, ou pas devant la caméra :

1. Affiche `view.objects.len()`. À 0, il manque une `Appearance`, l'entité est `Hidden`, ou `scene.build_view` n'est pas appelée.
2. As-tu copié les caméras dans la vue ? Sinon, la caméra est à l'origine, souvent à l'intérieur de l'objet.
3. L'objet est-il devant ? Une caméra regarde vers -Z. `look_at` évite de se tromper.
4. Est-il vu de dos ? Un carré ou un triangle est tourné vers +Z, et son dos est invisible.
5. `GpuMeshes::update` est-elle appelée à chaque frame ? Sans elle, aucun mesh n'arrive sur le GPU.

### Un objet est magenta

Son matériau ou sa texture ont été enlevés avec `remove`. Au-delà de 4094 textures, la place manque aussi : une erreur l'écrit dans les journaux. Sur un modèle, c'est une image illisible : un avertissement dit laquelle.

### Les objets ont la place ou la couleur d'un autre

La liste envoyée au shader et celle donnée à `GpuMeshes::draw` ne sont pas dans le même ordre. Voir [`GpuMeshes`](07-rendu.md#gpumeshes).

### Le mouvement est saccadé

- L'entité bouge dans `input` au lieu de bouger dans `update` ou dans un système.
- `scene.build_view` ne reçoit pas l'`interpolation` donnée par `GameState::build_view`.
- `scene.update` est appelée après le déplacement : elle retient alors la mauvaise position.

### Une touche est ratée, ou compte deux fois

Elle est lue ou appliquée au mauvais moment : voir [Trois moments, trois usages](02-a-savoir.md#trois-moments-trois-usages).

### L'image est trop claire, ou délavée

Une couleur est convertie deux fois en sRGB. Un shader ne doit faire aucune conversion : voir [Linéaire ou sRGB](02-a-savoir.md#linéaire-ou-srgb).

### Un réglage du tone mapping ne change rien

Le graphe a-t-il une passe `FullScreenPass::tone_mapping` ? Est-elle dans `disabled_passes` ? L'état écrit-il bien dans `view.tone_mapping` à chaque `build_view` ? La vue repart de zéro à chaque frame.

### Les contours couvrent les zones claires

La passe `outline` est avant le tone mapping. Voir [l'ordre](09-effets.md#les-ajouter).

### Le jeu est lent

Lance-le avec `--release`, puis ouvre la fenêtre des mesures, avec F1 dans les exemples : [`StatsPanel`](10-debogage.md#les-mesures-de-temps).
