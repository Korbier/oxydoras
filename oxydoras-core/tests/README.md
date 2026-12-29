# Tests de oxydoras-core

Chaque test est aussi un exemple : il montre comment se servir d'une partie du moteur, puis vérifie le résultat. Pour apprendre à se servir du moteur, commence plutôt par sa [documentation](../../doc/oxydoras-core/README.md).

| Fichier | Ce qu'il montre |
| --- | --- |
| `000_config.rs` | Lire les réglages dans un fichier TOML, le créer s'il manque, et comprendre un refus |
| `001_errors.rs` | Transmettre une erreur de Vulkan avec `?`, et retrouver la cause d'origine |
| `002_input.rs` | Lire le clavier et la souris pendant une frame, sans perdre un appui bref ni garder une touche coincée |
| `003_frame_clock.rs` | Simuler le jeu à vitesse constante, quelle que soit la durée des frames |
| `004_game_states.rs` | Empiler et remplacer des états, choisir qui avance, et transmettre les erreurs du jeu |
| `005_presenter.rs` | Dessiner des frames avec un `Renderer`, suivre les changements de taille, et comprendre une erreur de rendu |
| `006_camera.rs` | Placer une caméra, la déplacer au clavier et à la souris, et trouver où un point arrive à l'écran |
| `007_scene_view.rs` | Montrer le jeu au rendu, entre deux pas de simulation ou derrière un menu pause |
| `008_cameras.rs` | Voir la même scène sous plusieurs angles, changer de caméra principale et donner à chacune son contrôleur |
| `009_frame_arena.rs` | Envoyer au GPU des données qui changent à chaque frame, sans créer de buffer |
| `010_depth.rs` | Dessiner avec la profondeur, pour que ce qui est près cache ce qui est loin |
| `011_meshes.rs` | Créer les formes de base (triangle, carré, cube et sphère) et un terrain |
| `012_scene.rs` | Créer des entités qui se suivent, les faire avancer avec des systèmes, et les afficher entre deux pas de simulation |
| `013_objects.rs` | Donner une forme et une couleur à une entité, la cacher avec ses enfants, et retrouver les objets dans la vue |
| `014_scene_file.rs` | Décrire une scène et ses lumières dans un fichier TOML, retrouver ses entités par leur nom, et comprendre un refus |
| `015_meshes.rs` | Envoyer des meshes au GPU, les désigner par des handles, et en changer pendant que le GPU dessine |
| `016_indirect_draw.rs` | Dessiner des objets de formes différentes en un seul appel, avec ou sans dessin indirect |
| `017_materials.rs` | Donner des matériaux au rendu, les partager entre des objets, et les changer pendant que le GPU dessine |
| `018_staging.rs` | Copier de grosses données dans la mémoire du GPU, sans faire grossir l'arène de la frame |
| `019_textures.rs` | Poser des textures sur des objets, et les remplacer pendant que le GPU dessine |
| `020_render_graph.rs` | Dessiner en plusieurs passes, où l'une relit l'image d'une autre, appliquer les effets du moteur, et refuser un graphe impossible |
| `021_tone_mapping.rs` | Dessiner une scène en HDR, puis choisir la courbe et l'exposition qui la ramènent à l'écran |
| `022_debug_gui.rs` | Afficher une interface de débogage par-dessus le jeu, avec les bonnes couleurs, et envoyer des commandes au jeu par un canal |
| `023_stats.rs` | Mesurer où passe le temps d'une image : chaque étape sur le CPU, et chaque passe sur le GPU |
| `024_scene_inspector.rs` | Montrer l'arbre des entités dans l'inspecteur, et les modifier, lumières comprises, pendant que le jeu tourne |
| `025_pass_switches.rs` | Couper des passes du render graph pendant que le jeu tourne |
| `026_audio.rs` | Jouer un morceau, le faire évoluer, le relire quand il change, et passer à un autre |
| `027_gui_channels.rs` | Faire communiquer le jeu et son interface dans les deux sens, et suivre leurs échanges dans les traces |
| `028_sounds.rs` | Charger un bruitage, et le jouer à chaque événement, plus ou moins aigu |
| `029_lights.rs` | Éclairer une scène avec un soleil, une ampoule ou un phare, et voir ce que changent la rugosité et le métal |
| `030_normal_maps.rs` | Donner du relief à une surface plate avec une normal map, et calculer les tangentes dont elle a besoin |
| `031_models.rs` | Lire un modèle glTF, en poser plusieurs exemplaires dans la scène, et comprendre un fichier refusé |
| `032_surface_textures.rs` | Changer le métal, la rugosité, l'occlusion et l'émission à chaque pixel, avec deux textures |
| `033_transparency.rs` | Dessiner du verre dans le bon ordre, une découpe, une surface à deux faces et un objet en miroir |
| `034_upload_budget.rs` | Envoyer une grande texture et un gros mesh en plusieurs frames, suivre leur état, annuler en route |
| `035_loading_thread.rs` | Lire des fichiers et calculer des ressources pendant que le jeu continue, poser un modèle avant qu'il soit lu, réessayer après un échec |
| `036_priorities.rs` | Demander par le dessin, le plus proche d'abord, imposer une priorité, charger une pièce avec son propre avancement |
| `037_effects.rs` | Appliquer chaque effet du moteur, avec la profondeur ou plusieurs passes s'il le faut, et le couper |
| `038_stats_with_f1.rs` | Ouvrir la fenêtre des mesures avec F1, avec ou sans render graph |
| `039_animations.rs` | Jouer les animations d'un modèle glTF, en changer, et corriger un nœud après elles |
| `040_skeletons.rs` | Déformer un mesh avec un squelette, écrit par le jeu ou lu dans un modèle glTF |
| `041_animation_fade.rs` | Passer d'une animation à l'autre sans saut, et en changer depuis l'inspecteur |

Les numéros vont du plus simple au plus évolué. Un nouveau fichier prend le numéro suivant.

```sh
cargo test -p oxydoras-core
```

Aucun n'ouvre de fenêtre. Seuls `005`, `009`, `010`, `015`, `016`, `017`, `018`, `019`, `020`, `021`, `022`, `023`, `024`, `025`, `029`, `030`, `031`, `032`, `033`, `034`, `035`, `036`, `037`, `038` et `040` ont besoin d'un pilote Vulkan et des validation layers : voir le [mode d'emploi](../../oxydoras-ext-vulkan/tests/README.md) d'`oxydoras-ext-vulkan`. Ils sont ignorés si le pilote ne propose pas `VK_EXT_headless_surface`.

La fenêtre et la boucle, dans `application`, s'essaient avec les [exemples](../../oxydoras-example/README.md) de core, à partir de `1002_triangle_core`.
