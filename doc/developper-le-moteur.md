# Développer le moteur

[Documentation](README.md)

Ce guide s'adresse à qui veut modifier Oxydoras : ajouter une fonctionnalité, corriger une erreur, ou comprendre où passe le code. Il suppose que tu as fait le tutoriel [Ton premier jeu](premier-jeu.md), et que tu sais ce que sont un `GameState`, un `Renderer` et une `SceneView`.

- [Les crates](#les-crates)
- [Le trajet d'une frame dans le code](#le-trajet-dune-frame-dans-le-code)
- [Le trajet d'une ressource](#le-trajet-dune-ressource)
- [Où ajouter quoi](#où-ajouter-quoi)
- [Les règles du projet](#les-règles-du-projet)
- [Vérifier son travail](#vérifier-son-travail)
- [Les shaders](#les-shaders)
- [Enquêter sur un problème](#enquêter-sur-un-problème)

## Les crates

```mermaid
flowchart TD
    games["oxydoras-alpha, oxydoras-example<br/>jeux et exemples"] --> core["oxydoras-core<br/>le moteur"]
    games -. "pour leurs passes" .-> vulkan
    core --> vulkan["oxydoras-ext-vulkan<br/>accès à Vulkan"]
    core --> strudel["oxydoras-ext-strudel<br/>calcul du son"]
    vulkan --> vma["oxydoras-ext-vma<br/>mémoire du GPU"]
```

**Une flèche ne se remonte jamais** : `core` dépend des `ext`, pas l'inverse. `ext-vulkan` ne sait pas ce qu'est une scène, `ext-strudel` ne sait pas ce qu'est une carte son.

| Crate | Ce qui y va | Ce qui n'y va pas |
| --- | --- | --- |
| `oxydoras-core` | Ce qui sert à plusieurs jeux | Les règles d'un jeu en particulier |
| `oxydoras-ext-vulkan` | Ce que Vulkan sait faire, rendu sûr et pratique | Une scène, un matériau, une fenêtre |
| `oxydoras-ext-vma` | Le binding de VMA, une bibliothèque C++ | Du code propre à Oxydoras |
| `oxydoras-ext-strudel` | Le langage musical et la synthèse | La sortie vers les haut-parleurs, qui est dans `core::audio` |
| `oxydoras-example` | Un programme par fonctionnalité | Du code partagé entre exemples |
| `oxydoras-alpha` | Le casse-briques | |

`tools/verif-binding` est à part : ce programme compare le binding Vulkan au registre officiel. Il n'est pas dans le workspace, donc `cargo test --workspace` ne le lance pas.

L'intérieur de chaque crate est décrit dans sa propre documentation : [`core`](oxydoras-core/01-structure.md), [`ext-vulkan`](oxydoras-ext-vulkan/01-structure.md), [`ext-strudel`](oxydoras-ext-strudel/04-comment-ca-marche.md#les-modules).

## Le trajet d'une frame dans le code

C'est le meilleur chemin pour une première lecture du code. Ouvre les fichiers dans cet ordre, à partir d'`oxydoras-core/src` :

| Étape | Où | Ce qui se passe |
| --- | --- | --- |
| 1. winit demande une image | [`application/mod.rs`](../oxydoras-core/src/application/mod.rs), `window_event` | winit tient la boucle et appelle le moteur. `RedrawRequested` lance une frame, les autres événements vont dans `Input` |
| 2. La frame se déroule | [`application/engine.rs`](../oxydoras-core/src/application/engine.rs), `run_frame` | La fonction à lire en premier : toutes les étapes suivantes y sont, dans l'ordre |
| 3. Les entrées | [`input/mod.rs`](../oxydoras-core/src/input/mod.rs), `take_view` | Les événements reçus deviennent une `InputView`, figée pour toute la frame. L'état du dessus la reçoit dans `input` |
| 4. La simulation | [`application/frame_clock.rs`](../oxydoras-core/src/application/frame_clock.rs), `advance` | L'horloge dit combien de pas rattraper, de 0 à 5. Chacun appelle `update`, puis `Scene::update` |
| 5. La vue | [`scene/mod.rs`](../oxydoras-core/src/scene/mod.rs), `build_view` | La hiérarchie est parcourue du parent vers les enfants. Objets, os et lumières sont recopiés dans la `SceneView` |
| 6. L'image de la fenêtre | [`rendering/frame/presenter.rs`](../oxydoras-core/src/rendering/frame/presenter.rs), `draw` | Attendre la fence, demander une image au swapchain, ouvrir le command buffer |
| 7. Le `Renderer` du jeu | `render`, dans le jeu | Envoyer les ressources nouvelles au GPU, puis exécuter le render graph |
| 8. Les passes | [`rendering/graph/render_graph.rs`](../oxydoras-core/src/rendering/graph/render_graph.rs), `execute` | Pour chaque passe : les barrières, `begin_rendering`, puis son `record` |
| 9. L'envoi | `draw` encore | `submit` donne les commandes au GPU, `present` donne l'image à l'écran |
| 10. L'attente | `run_frame` encore | Attendre qu'une place se libère, puis demander à winit l'image suivante |

Deux choix expliquent cet ordre :

- **La `SceneView` est une copie**, sans lien vers le jeu. Le rendu ne connaît ni les entités, ni `bevy_ecs`, et pourra un jour passer dans son propre thread.
- **L'attente est à la fin**, pas au début. Les événements arrivent entre deux frames : le jeu lit donc toujours les plus récents.

## Le trajet d'une ressource

Un mesh, une texture ou un matériau suit un autre chemin, une seule fois :

```mermaid
flowchart LR
    game["le jeu<br/>assets.meshes.add"] -- "Handle" --> game
    game -- "file" --> gpu["GpuMeshes::update<br/>dans le Renderer"]
    loader["thread de chargement<br/>asset/loader.rs"] -- "file" --> gpu
    gpu -- "Staging, budget par frame" --> memory["mémoire du GPU"]
```

1. Le jeu reçoit tout de suite un [handle](oxydoras-core/02-a-savoir.md#les-handles). Le contenu part dans une file.
2. `GpuMeshes`, `GpuTextures` et `GpuMaterials`, dans [`rendering/gpu`](../oxydoras-core/src/rendering/gpu), vident cette file au début de chaque frame.
3. La copie passe par [`Staging`](oxydoras-core/07-rendu.md#staging), avec un budget d'octets par frame. Une grosse texture arrive donc en plusieurs images.
4. Tant qu'elle n'est pas arrivée en entier, les objets qui s'en servent ne sont pas dessinés.

Rien n'est détruit tout de suite : le GPU lit peut-être encore l'ancien contenu. Chaque collection garde ce qu'elle remplace jusqu'à ce que les frames en vol soient finies.

## Où ajouter quoi

Les chemins sans nom de crate partent d'`oxydoras-core/src`.

| Pour ajouter… | Les fichiers à toucher, dans l'ordre |
| --- | --- |
| **Un composant** du moteur | Son fichier dans `scene/`, puis `scene/mod.rs` pour l'exporter. S'il change l'image : un champ dans `scene/scene_view.rs`, rempli par `Scene::build_view`. S'il doit s'éditer : `scene/scene_file.rs`, `scene/inspection.rs` et `rendering/debug/scene_inspector.rs`. `Light` est un bon modèle |
| **Un champ de matériau** | `rendering/asset/material.rs`, `rendering/gpu/gpu_materials.rs`, puis `oxydoras-core/shaders/material.glsl`. S'il vient d'un fichier : `scene/gltf_reader.rs` et `scene/scene_file.rs`. [Recompile](#les-shaders) ensuite tous les shaders |
| **Un réglage** du moteur | `application/config/`, avec sa valeur par défaut et sa vérification dans `validate` |
| **Un réglage du rendu**, changé pendant le jeu | Un champ dans `scene/scene_view.rs`, que la passe lit. `tone_mapping` est le modèle |
| **Un effet** plein écran | [Ajouter un effet au moteur](oxydoras-core/09-effets.md#ajouter-un-effet-au-moteur) |
| **Une passe** d'un autre genre | `rendering/passes/`, avec le trait [`Pass`](oxydoras-core/08-render-graph.md) |
| **Une erreur** | Une variante dans `error.rs`, avec son message en français, et sa ligne dans [Erreurs et dépannage](oxydoras-core/11-erreurs.md) |
| **Une fonction de Vulkan** | Les trois couches, de bas en haut : [Ajouter une fonctionnalité](oxydoras-ext-vulkan/01-structure.md#ajouter-une-fonctionnalité) |
| **Une fonction de Strudel**, un son | [Ajouter quelque chose](oxydoras-ext-strudel/04-comment-ca-marche.md#ajouter-quelque-chose) |
| **Un jeu** | Un crate à côté d'`oxydoras-alpha`, comme dans le [tutoriel](premier-jeu.md#1-créer-le-projet). Pour qu'il soit vérifié comme les autres, ajoute-le dans [`tests-vulkan.yml`](../.github/workflows/tests-vulkan.yml), partout où `oxydoras-alpha` apparaît |

Une fonctionnalité est finie quand elle a ses quatre morceaux :

1. **le code**, avec un commentaire de documentation sur ce qui est public ;
2. **un test**, avec le numéro suivant ;
3. **un exemple**, si elle se voit ou s'entend : [mode d'emploi](../oxydoras-example/README.md#ajouter-un-exemple) ;
4. **la documentation** : une section, et une ligne dans le tableau « Trouver un objet » du crate. Une limite levée quitte [Les limites actuelles](oxydoras-core/02-a-savoir.md#les-limites-actuelles).

## Les règles du projet

**La langue.** Le code est en anglais : types, fonctions, fichiers, noms de tests. Les commentaires, la documentation et les messages d'erreur sont en français.

**Le rangement.** Dans `core`, un répertoire par domaine (`application`, `audio`, `input`, `rendering`, `scene`), et rien d'autre à la racine de `src` qu'`error.rs`, `lib.rs` et `documentation.rs`.

**Le style.** Les appels tiennent sur une ligne, jusqu'à 240 colonnes. `rustfmt.toml` contient ces réglages : `cargo fmt` s'en charge.

**Les numéros.** Tests et exemples sont numérotés du plus simple au plus évolué. Un nouveau prend le numéro suivant, et les anciens gardent le leur. Pour les exemples, le chiffre des milliers donne le module : 1 pour `core`, 2 pour `ext-vulkan`, 3 pour `ext-strudel`.

**Les exemples sont autonomes.** Chacun a tout son code dans son dossier, quitte à copier. Corriger une passe oblige donc à reporter la correction dans ses copies.

**`unsafe` s'explique.** Un bloc `unsafe` est précédé d'un commentaire `// SAFETY:` qui dit pourquoi l'appel est permis. Une fonction `unsafe` a une section `# Safety`.

**Les wrappers restent cachés.** Hors d'`ext-vulkan`, tout passe par `toolkit`. S'il manque quelque chose, on l'ajoute à `toolkit`. Aucun autre crate ne demande la feature `low-level`.

**Les dépendances.** `bevy_ecs` est déclaré à la racine, pour que le moteur et les jeux aient la même version. `glam` passe par `oxydoras_core::glam`, pour la même raison.

**La documentation.** Une page par sujet, dans `doc/`. Son code est vérifié :

| Pages | Vérifiées par |
| --- | --- |
| `doc/oxydoras-core`, `doc/oxydoras-ext-vulkan`, `doc/oxydoras-ext-strudel` | `cargo test -p <crate> --doc`. Une nouvelle page se déclare dans le `src/documentation.rs` du crate |
| Les morceaux Strudel, en blocs `js` | `cargo test -p oxydoras-ext-strudel --test 011_documentation` |
| [Ton premier jeu](premier-jeu.md) | `cargo test -p oxydoras-example --test tutorial`, qui compare la page à l'exemple `1033_first_game` |

Les liens et les ancres, eux, ne sont vérifiés par rien : relis-les après avoir renommé un titre.

## Vérifier son travail

Avant de proposer une modification :

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p oxydoras-ext-vulkan -p oxydoras-core -p oxydoras-alpha -- -D warnings   # sans les tests, donc sans la feature low-level
cargo test --workspace
```

- Pendant le travail, ne lance que ce qui te concerne : `cargo test -p oxydoras-core --test 029_lights`.
- Les tests qui dessinent ont besoin d'un pilote Vulkan 1.3 et des validation layers. Sans carte graphique, `lavapipe` suffit : [mode d'emploi](../oxydoras-ext-vulkan/tests/README.md).
- Un test échoue aussi quand les validation layers signalent une faute, même si l'image est bonne.
- La fenêtre et la boucle n'ont pas de test : lance un exemple sous Windows.

Les actions GitHub refont ces vérifications à chaque pull request, avec lavapipe, sous Linux. Elles compilent aussi le jeu et les exemples pour Windows, et comparent le binding au [registre de Khronos](../tools/verif-binding/README.md). Elles fixent une version de Rust, écrite dans [`tests-vulkan.yml`](../.github/workflows/tests-vulkan.yml) : une version plus récente de clippy peut donner d'autres conseils.

## Les shaders

Un shader est un fichier GLSL (`.vert`, `.frag`), compilé en `.spv` par `glslangValidator`. **Les `.spv` sont dans le dépôt**, et `cargo` ne les refait pas : après une modification, recompile, et enregistre les deux fichiers.

| Où | Pour |
| --- | --- |
| `oxydoras-core/shaders` | Les `.glsl` à inclure : lumières, matériaux, squelettes |
| `oxydoras-core/src/rendering/passes/shaders` | Les effets et l'interface, inclus dans le programme |
| `oxydoras-core/tests/shaders`, `oxydoras-ext-vulkan/tests/shaders` | Les tests |
| `oxydoras-example/examples/*/shaders`, `oxydoras-alpha/res/shaders` | Les exemples et le jeu |

Un `.spv` contient une copie des fichiers inclus. Changer un `.glsl` d'`oxydoras-core/shaders` demande donc de recompiler tous ceux qui s'en servent. Dans un terminal Git Bash, depuis la racine du dépôt :

```sh
for shader in oxydoras-example/examples/*/shaders/*.{vert,frag} oxydoras-alpha/res/shaders/*.{vert,frag} oxydoras-core/tests/shaders/*.{vert,frag}; do
    glslangValidator -V -Ioxydoras-core/shaders "$shader" -o "$shader.spv"
done
```

Une structure lue par un shader existe deux fois, en Rust et en GLSL : les champs doivent être dans le même ordre et aux mêmes places. C'est la première chose à vérifier devant une image absurde.

## Enquêter sur un problème

| Symptôme | Par où commencer |
| --- | --- |
| Un message `VUID-…` dans la console | [Les validation layers](oxydoras-ext-vulkan/09-erreurs.md#les-validation-layers) |
| Rien ne s'affiche, ou une image fausse | [Que faire quand…](oxydoras-ext-vulkan/09-erreurs.md#que-faire-quand) pour Vulkan, [Erreurs et dépannage](oxydoras-core/11-erreurs.md) pour le moteur |
| Des saccades, un jeu lent | F1 dans un exemple, puis [Les mesures de temps](oxydoras-core/10-debogage.md#les-mesures-de-temps) |
| Un effet douteux | [Couper des passes](oxydoras-core/10-debogage.md#couper-des-passes) une par une |
| Un objet mal placé ou absent | [L'inspecteur de scène](oxydoras-core/10-debogage.md#linspecteur-de-scène) |
| « Pourquoi est-ce fait ainsi ? » | Le [programme](feuille-de-route/programme.md) garde les choix et leurs raisons, `git log` le reste |

Pour savoir quoi faire ensuite : [ce qui reste](feuille-de-route/programme.md#ensuite).
