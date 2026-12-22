# Oxydoras

Un moteur de rendu 3D en Rust, sur Vulkan. Le projet est avant tout pédagogique : le binding Vulkan est écrit à la main, au fur et à mesure des besoins du moteur.

## Contenu

| Dossier | Contenu |
| --- | --- |
| `oxydoras-vulkan` | Le binding Vulkan : fonctions, structures et constantes |
| `oxydoras-vulkan/tests` | Les tests, qui servent aussi d'exemples. À lire dans l'ordre pour découvrir le binding |
| `tools/verif-binding` | L'outil qui compare le binding au registre officiel de Khronos |
| `constats` | Les relectures du code, par date |

## Compiler

Il faut [Rust](https://rustup.rs/) et un système 64 bits, Windows ou Linux. À l'exécution, il faut un pilote Vulkan 1.3.

```sh
cargo build
cargo test -p oxydoras-vulkan
```

Les tests demandent aussi les validation layers, fournies par le [SDK Vulkan](https://vulkan.lunarg.com/). Leur [mode d'emploi](oxydoras-vulkan/tests/README.md) détaille l'installation, y compris sans GPU.

Sous Windows, cet exemple affiche un triangle dans une fenêtre :

```sh
cargo run -p oxydoras-vulkan --example triangle
```

## Avant de proposer une modification

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p oxydoras-vulkan
```

Les actions GitHub refont ces vérifications, et comparent le binding à Khronos.
