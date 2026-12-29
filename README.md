# Oxydoras

Un moteur 3D en Rust, sur Vulkan, et les jeux faits avec. Le projet est avant tout pédagogique : le binding Vulkan est écrit à la main, au fur et à mesure des besoins du moteur.

![Un village au crépuscule, dessiné par le moteur](doc/oxydoras-core/images/effets/bloom.jpg)

## Par où commencer

| Je veux… | Lire |
| --- | --- |
| **Faire un jeu** avec le moteur | [Ton premier jeu](doc/premier-jeu.md), un tutoriel qui part d'un dossier vide |
| **Modifier le moteur** | [Développer le moteur](doc/developper-le-moteur.md), le guide du développeur |
| Voir ce qu'il sait faire | Les [exemples](oxydoras-example/README.md), un par fonctionnalité |
| Tout le reste | La [documentation](doc/README.md), avec les étapes conseillées et un [glossaire](doc/glossaire.md) |

## Lancer quelque chose

Il faut Windows, [Rust](https://rustup.rs/), les outils C++ de Visual Studio et un pilote Vulkan 1.3 : les détails sont dans [Avant tout : installer](doc/README.md#avant-tout--installer). Puis, depuis la racine du dépôt :

```sh
cargo run --release -p oxydoras-example --example 1004_solar_system   # un petit système solaire
cargo run --release -p oxydoras-example --example 1029_effects        # tous les effets du moteur
cargo run --release -p oxydoras-alpha                                 # un casse-briques, avec musique et bruitages
```

Sous Linux, tout compile et les tests passent, mais le moteur ne sait pas encore y ouvrir de fenêtre. Il faut `g++`, pour les deux bibliothèques en C++.

## Ce que contient le dépôt

Les crates forment trois familles : le moteur, ceux qui s'en servent, et les technologies qu'il utilise. `core` dépend des `ext`, jamais l'inverse.

| Dossier | Contenu | Documentation |
| --- | --- | --- |
| **Le moteur** | | |
| `oxydoras-core` | Fenêtre, boucle de jeu, scène, lumières, modèles glTF animés, chargement pendant le jeu, effets, son, outils de débogage | [Pages](doc/oxydoras-core/README.md), [tests](oxydoras-core/tests/README.md) |
| **Ceux qui s'en servent** | | |
| `oxydoras-alpha` | Le premier jeu : un casse-briques | [README](oxydoras-alpha/README.md) |
| `oxydoras-example` | De petits programmes complets, un par fonctionnalité | [README](oxydoras-example/README.md) |
| **Les technologies** | | |
| `oxydoras-ext-vulkan` | L'accès à Vulkan, en trois couches : `binding`, `wrappers` et `toolkit` | [Pages](doc/oxydoras-ext-vulkan/README.md), [tests](oxydoras-ext-vulkan/tests/README.md) |
| `oxydoras-ext-vma` | Le binding de [Vulkan Memory Allocator](https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator), la bibliothèque d'AMD qui gère la mémoire du GPU | Dans le code |
| `oxydoras-ext-strudel` | La musique programmée : il lit un morceau écrit en Strudel et en calcule le son | [Pages](doc/oxydoras-ext-strudel/README.md), [tests](oxydoras-ext-strudel/tests/README.md) |
| **À côté** | | |
| `tools/verif-binding` | L'outil qui compare le binding Vulkan au registre officiel de Khronos | [README](tools/verif-binding/README.md) |
| `doc` | Toute la documentation, la [feuille de route](doc/feuille-de-route/programme.md) et les relectures du code | [Page d'accueil](doc/README.md) |

## Proposer une modification

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p oxydoras-ext-vulkan -p oxydoras-core -p oxydoras-alpha -- -D warnings   # sans les tests, donc sans la feature low-level
cargo test --workspace
```

Les tests demandent les validation layers, fournies par le [SDK Vulkan](https://vulkan.lunarg.com/). Leur [mode d'emploi](oxydoras-ext-vulkan/tests/README.md) détaille l'installation, y compris sans GPU. Les actions GitHub refont ces vérifications. Les règles du projet sont dans [Développer le moteur](doc/developper-le-moteur.md#les-règles-du-projet).

## Licence

Oxydoras est sous [licence MIT](LICENSE) : chacun peut l'utiliser, le modifier et le redistribuer, même dans un jeu vendu, à condition de garder le texte de la licence.

Le code repris d'autres projets garde la sienne :

| Code | Origine | Licence |
| --- | --- | --- |
| `oxydoras-ext-vma/vendor` | Vulkan Memory Allocator et les en-têtes de Vulkan | [MIT, et Apache 2.0 ou MIT](oxydoras-ext-vma/vendor/README.md) |
| La fonction `neutral` de [`tone_mapping.frag`](oxydoras-core/src/rendering/passes/shaders/tone_mapping.frag) | [Khronos PBR Neutral](https://github.com/KhronosGroup/ToneMapping), modifiée | [Apache 2.0](oxydoras-core/licenses/Apache-2.0.txt) |
