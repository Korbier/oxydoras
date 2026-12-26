# Tests de oxydoras-core

Chaque test est aussi un exemple : il montre comment se servir d'une partie du moteur, puis vérifie le résultat.

| Fichier | Ce qu'il montre |
| --- | --- |
| `000_config.rs` | Lire les réglages dans un fichier TOML, le créer s'il manque, et comprendre un refus |
| `001_errors.rs` | Transmettre une erreur de Vulkan avec `?`, et retrouver la cause d'origine |
| `002_input.rs` | Lire le clavier et la souris pendant une frame, sans perdre un appui bref ni garder une touche coincée |
| `003_frame_clock.rs` | Simuler le jeu à vitesse constante, quelle que soit la durée des frames |
| `004_game_states.rs` | Empiler et remplacer des états, choisir qui avance, et transmettre les erreurs du jeu |

Les numéros vont du plus simple au plus évolué. Un nouveau fichier prend le numéro suivant.

```sh
cargo test -p oxydoras-core
```

Ces tests n'ont besoin ni de fenêtre, ni de pilote Vulkan.
