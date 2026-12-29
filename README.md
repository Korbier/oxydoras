# Oxydoras

Un moteur de rendu 3D en Rust, sur Vulkan. Le projet est avant tout pédagogique : le binding Vulkan est écrit à la main, au fur et à mesure des besoins du moteur.

## Contenu

Les crates forment trois familles : le moteur (`oxydoras-core`), ceux qui s'en servent (`oxydoras-alpha`, `oxydoras-example`), et les technologies qu'il utilise (`oxydoras-ext-…`). `core` dépend des `ext`, jamais l'inverse.

| Dossier | Contenu |
| --- | --- |
| `oxydoras-ext-vulkan` | L'accès à Vulkan, en trois couches (voir plus bas) |
| `oxydoras-core` | Le moteur, bâti sur `oxydoras-ext-vulkan` et `oxydoras-ext-strudel` : la fenêtre et la boucle de jeu, la scène, les lumières, les modèles glTF, leurs squelettes et leurs animations, le chargement pendant le jeu, les effets, les outils de débogage, la musique et les bruitages. En cours d'écriture : le fondu entre deux animations vient ensuite. Ses [tests](oxydoras-core/tests/README.md) servent d'exemples |
| `oxydoras-alpha` | Le premier jeu fait avec le moteur, un [casse-briques](oxydoras-alpha/README.md). Raquette, balle, briques, score, vies, pause, musique et bruitages. Sous Windows : `cargo run -p oxydoras-alpha` |
| `oxydoras-ext-vma` | Le binding de [Vulkan Memory Allocator](https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator) (VMA), la bibliothèque C++ d'AMD qui gère la mémoire du GPU. Il ne dépend pas de `oxydoras-ext-vulkan` |
| `oxydoras-ext-strudel` | La musique programmée : il lit un morceau écrit en Strudel et en calcule le son, que `oxydoras-core` envoie à la carte son. Il ne dépend ni de Vulkan ni du moteur |
| `oxydoras-ext-vulkan/tests` | Les tests : une fonctionnalité à la fois, sans fenêtre. À lire dans l'ordre : le binding d'abord, puis les wrappers et toolkit |
| `oxydoras-example` | Les [exemples](oxydoras-example/README.md) : de petits programmes complets, pour apprendre à se servir du moteur |
| `tools/verif-binding` | L'outil qui compare le binding au registre officiel de Khronos |
| `doc/oxydoras-ext-vulkan` | La [documentation d'`oxydoras-ext-vulkan`](doc/oxydoras-ext-vulkan/README.md) : premiers pas, exemples pour chaque objet, erreurs courantes |
| `doc/oxydoras-core` | La [documentation d'`oxydoras-core`](doc/oxydoras-core/README.md) : premiers pas, scène, [modèles 3D](doc/oxydoras-core/13-modeles.md), chargement, rendu, [effets](doc/oxydoras-core/09-effets.md), [son](doc/oxydoras-core/12-audio.md) et outils de débogage |
| `doc/oxydoras-ext-strudel` | La [documentation d'`oxydoras-ext-strudel`](doc/oxydoras-ext-strudel/README.md) : écrire une musique ou un bruitage, tous les sons et les effets, et comment le son est calculé |
| `doc/constats` | Les relectures du code, par date. Elles gardent les noms de leur époque : `oxydoras-vulkan` s'appelle `oxydoras-ext-vulkan` depuis le 27 décembre 2026 |
| `doc/feuille-de-route` | La [suite du moteur](doc/feuille-de-route/README.md) : les fonctionnalités à venir, dans quel ordre et comment les aborder |

## Les couches de `oxydoras-ext-vulkan`

| Module | Rôle | Exemple |
| --- | --- | --- |
| `binding` | Les fonctions, structures et constantes de Vulkan, telles quelles. Les fonctions sont `unsafe` | `VkBufferCreateInfo` |
| `wrappers` | Un type par objet Vulkan, qui le détruit tout seul et garde ses parents en vie. Tous les réglages restent à l'appelant. Privé hors de ce crate, voir plus bas | `RawBuffer` |
| `toolkit` | Des objets prêts à l'emploi, qui font les choix courants : GPU, mémoire, swapchain. C'est la couche à utiliser | `Buffer` |

La [documentation](doc/oxydoras-ext-vulkan/README.md) présente chaque objet avec un exemple.

Les autres crates passent par `toolkit`, qui réexporte dans `toolkit::vk` les types du binding dont ils ont besoin. La feature `low-level` rend `wrappers` public : les tests d'`oxydoras-ext-vulkan` l'activent tout seuls, et aucun autre crate ne doit la demander.

## Compiler

Il faut [Rust](https://rustup.rs/), un compilateur C++ pour VMA et un système 64 bits, Windows ou Linux. Sous Windows, le compilateur vient avec les outils de Visual Studio dont Rust se sert déjà (« Développement Desktop en C++ »). Sous Linux, c'est `g++`. À l'exécution, il faut un pilote Vulkan 1.3.

```sh
cargo build
cargo test --workspace
```

Les tests demandent aussi les validation layers, fournies par le [SDK Vulkan](https://vulkan.lunarg.com/). Leur [mode d'emploi](oxydoras-ext-vulkan/tests/README.md) détaille l'installation, y compris sans GPU.

Sous Windows, cet exemple affiche un petit système solaire dans une fenêtre. Les autres sont dans [`oxydoras-example`](oxydoras-example/README.md) :

```sh
cargo run -p oxydoras-example --example 1004_solar_system
```

## Avant de proposer une modification

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p oxydoras-ext-vulkan -p oxydoras-core -p oxydoras-alpha -- -D warnings   # sans les tests, donc sans la feature low-level
cargo test --workspace
```

Les actions GitHub refont ces vérifications, et comparent le binding à Khronos.
