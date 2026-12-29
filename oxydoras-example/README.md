# Exemples d'Oxydoras

De petits programmes complets, pour apprendre à se servir du moteur. Chacun montre une fonctionnalité, dans une fenêtre, sauf ceux qui font du son (`1016_music`, `1018_sounds` et ceux de strudel), qui restent dans la console. Chacun a tout son code dans son dossier, shaders et fichiers compris : rien ne vient d'un autre exemple, quitte à se répéter. Les [tests](../oxydoras-ext-vulkan/tests/README.md), eux, vérifient chaque brique séparément, sans fenêtre.

| Exemple | Couche | Ce qu'il montre |
| --- | --- | --- |
| `1002_triangle_core` | core | Le triangle de `2001`, avec `Application` : il reste à écrire un `GameState`, que la touche Échap ferme, et un `Renderer`. La forme vient de `Mesh::triangle` |
| `1003_cubes` | core | Un monde en 3D : une caméra libre, sa matrice envoyée au shader à chaque frame, la profondeur, et 49 fois `Mesh::cube` en un seul appel |
| `1004_solar_system` | core | Une `Scene` d'entités qui se suivent : un soleil, une planète et sa lune, que la touche H cache ensemble. Son `Renderer` dessine n'importe quelle `SceneView` |
| `1005_scene_file` | core | Un mech décrit dans un fichier TOML, que la touche R relit sans fermer le jeu |
| `1006_meshes` | core | Un terrain créé avec `Mesh::terrain`, dont le jeu choisit la hauteur, et que la touche Espace remplace |
| `1007_indirect_draw` | core | 5 000 rochers tous différents, dessinés avec une seule commande. Avec ` -- direct`, il en faut 5 000 : la console donne le dessin vraiment utilisé, et le temps du CPU et du GPU |
| `1008_materials` | core | Une place où beaucoup d'objets partagent quelques matériaux : la touche Espace repeint tous les murs d'un coup |
| `1009_textures` | core | Une cour avec des pavés, des briques et du bois, dont le jeu calcule les textures : la touche Espace change les briques |
| `1010_render_graph` | core | Un village dessiné en trois passes : la scène, puis deux effets de core : ses contours et une vieille photo |
| `1011_hdr` | core | Quatre lampes de plus en plus fortes, dessinées en HDR : la touche Espace change la courbe qui ramène la lumière à l'écran, R et F changent l'exposition |
| `1012_debug_gui` | core | Une galerie de lampes, avec un panneau Dear ImGui pour régler le rendu pendant que le jeu tourne |
| `1013_stats` | core | Une foule de boules, dont un curseur change le nombre, et la fenêtre du moteur qui montre où passe le temps d'une image, sur le CPU et le GPU |
| `1014_scene_inspector` | core | Un mech, avec la fenêtre du moteur qui montre l'arbre des entités et permet de les modifier pendant que le jeu tourne |
| `1015_pass_switches` | core | Un village dessiné en plusieurs passes, avec une case à cocher par passe du render graph, pour voir ce que chaque effet apporte et ce qu'il coûte |
| `1016_music` | core | Un morceau joué en direct sur la carte son. Il change quand on enregistre `song.strudel`, ou quand on écrit `+lead`, `-hats`, `tension=0.8` ou `volume=0.5` dans la console |
| `1017_gui_channels` | core | Une balle qui rebondit, et un panneau relié au jeu dans les deux sens : il affiche les rebonds, et relance la balle. La console montre chaque échange |
| `1018_sounds` | core | Cinq bruitages de casse-briques, joués quand on écrit leur nom dans la console. `combo` joue huit briques de plus en plus aiguës. Un fichier `.strudel` modifié s'entend au prochain appel |
| `1019_lights` | core | Le soleil, deux ampoules et le phare d'un robot, sur des boules de plastique et d'or de plus en plus rugueuses. Un panneau règle chaque lumière. Son shader inclut `lighting.glsl`, l'éclairage du moteur |
| `1020_night_scene` | core | Une rue la nuit, décrite dans `night.toml` avec ses lampadaires, sa lune et le phare d'un robot. R relit le fichier, et l'inspecteur règle chaque lumière |
| `1021_normal_maps` | core | Un mur de briques plat, une boule, et une lampe qui passe devant. Une normal map leur donne du relief, et R la coupe. Ses textures sont calculées |
| `1022_models` | core | Un robot lu dans `robot.gltf`, ou ton propre modèle avec ` -- "C:\modèles\lantern.glb"`. N en ajoute un exemplaire, sans relire le fichier |
| `1023_surface_textures` | core | Des plaques d'acier peintes, usées et éclairées par de petites lampes, avec un seul matériau. T, O et L coupent la texture de surface, l'occlusion et l'émission |
| `1024_transparency` | core | Un manège de vitres colorées devant un grillage et des plantes découpés, et une lettre à côté de son reflet. V rend les vitres opaques, F ne montre qu'une face des feuilles et des vitres |
| `1025_streaming` | core | Une barre de chargement, puis un mur de tableaux calculés. N en ajoute un, qui apparaît quand sa texture est arrivée en entier. Un panneau montre l'état de chaque ressource en route |
| `1026_endless_world` | core | Un monde sans fin, calculé par le thread de chargement pendant qu'on le survole, avec des robots posés avant que leur fichier soit lu. Espace saute 500 mètres plus loin |
| `1027_level` | core | Un niveau complet : un hall derrière un écran de chargement, des pièces préparées pendant qu'on marche, puis un jardin de 120 menhirs que le dessin réclame, le plus proche d'abord. C fait passer un colosse devant tout le monde, 1 à 4 sautent d'une pièce à l'autre, R recommence |
| `1028_retro_effects` | core | Un village comme sur une vieille console : P coupe les gros pixels, C coupe l'écran cathodique |
| `1029_effects` | core | Tous les effets du moteur sur un village au crépuscule, avec une case par effet et deux boutons pour tout afficher ou tout cacher. N et B les passent en revue un par un, Espace compare avec l'image sans effet |
| `1030_animations` | core | Des robots marchent en rond, et un robot est un modèle glTF animé. 1 à 4 pour marcher, attendre, saluer et sauter, T pour que les têtes suivent la caméra, V pour changer de vitesse, P pour figer |
| `1031_skinning` | core | Un personnage d'un seul tenant marche, court et salue, une lampe à la main. 1 à 9 pour choisir l'animation, O pour voir ses os, C pour une foule de 100, V pour le ralenti, P pour figer. `-- <fichier>` ouvre un autre modèle, comme le renard de Khronos |
| `1032_character` | core | Diriger un personnage au clavier : il attend, marche, court avec Maj, et salue avec E. F compare les fondus entre animations, F2 ouvre l'inspecteur, qui change l'animation du second personnage |
| `1033_first_game` | core | Un premier jeu : un cube ramasse des boules, avec un score, une victoire et une nouvelle partie. Le tutoriel [Ton premier jeu](../doc/premier-jeu.md) le construit pas à pas |
| `2000_triangle_binding` | binding | Un triangle avec les fonctions de Vulkan seules, pour voir tout ce que le moteur fait à ta place |
| `2001_triangle_toolkit` | toolkit | Un triangle avec `Context`, `SwapChain` et `Pipeline` : deux frames en vol, `acquire`, `submit`, `present`, changement de taille et fenêtre réduite |
| `3000_patterns` | strudel | Des rythmes écrits en mini-notation, affichés dans la console : ce qui se joue, et quand. Donne ton propre motif avec ` -- "bd(3,8), hh*8"` |
| `3001_first_song` | strudel | Un premier morceau à six pistes, dont tous les sons sont calculés, écrit dans un fichier WAV à écouter |
| `3002_song_file` | strudel | Un morceau lu dans un fichier Strudel, `song.strudel`. Avec ` -- tension=1 +lead -hats`, on change un paramètre, et on ajoute ou coupe des pistes |
| `3003_modern_song` | strudel | Un morceau électro avec tous les effets, écrit dans un fichier WAV. L'exemple joue le rôle du jeu : les pistes entrent une par une et un paramètre ouvre les filtres |

Le chiffre des milliers donne le module : 1 pour `oxydoras-core`, 2 pour `oxydoras-ext-vulkan`, 3 pour `oxydoras-ext-strudel`. Dans un module, les numéros vont du plus simple au plus évolué.

Pour écrire ton propre jeu, suis le tutoriel [Ton premier jeu](../doc/premier-jeu.md), qui part de `1033_first_game`. Le [casse-briques](../oxydoras-alpha/README.md) montre ensuite un jeu un peu plus grand. La [documentation d'`oxydoras-core`](../doc/oxydoras-core/README.md) présente le moteur et ses effets, celle d'[`oxydoras-ext-vulkan`](../doc/oxydoras-ext-vulkan/README.md) explique chaque objet Vulkan, et celle d'[`oxydoras-ext-strudel`](../doc/oxydoras-ext-strudel/README.md) apprend à écrire de la musique.

## Lancer un exemple

Il faut Windows, car le binding ne sait pas encore créer de surface ailleurs, et un pilote Vulkan 1.3. Les exemples de strudel, `1016_music` et `1018_sounds` s'en passent, mais ces deux derniers restent muets hors de Windows.

```sh
cargo run -p oxydoras-example --example 1015_pass_switches
```

Dans tous les exemples de core qui ont une fenêtre, F1 ouvre et ferme celle des mesures de temps : le nombre d'images par seconde, et le temps de chaque étape sur le CPU et sur le GPU. Pour comparer deux exemples, lance-les avec `--release`, et regarde ces temps plutôt que les images par seconde : l'écran limite celles-ci, sauf dans `1007_indirect_draw`. Les deux triangles `2000` et `2001` n'ont pas cette fenêtre, car ils se passent de core, qui la dessine.

Au démarrage, chaque exemple affiche ses commandes dans la console : les touches, la souris et les options de lancement.

Les exemples activent les validation layers, fournies par le [SDK Vulkan](https://vulkan.lunarg.com/). Sans le SDK, ajoute `--release` : tous s'en passent alors, sauf `2000_triangle_binding`.

## Ajouter un exemple

Règle du projet : une nouvelle fonctionnalité du moteur, un nouvel exemple. Le code est en anglais, les commentaires et la documentation en français.

1. Crée un dossier avec le numéro suivant de son module, comme `examples/1034_my_topic/main.rs` pour core : cargo le trouve tout seul. Les exemples existants gardent leur numéro.
2. Mets tout ce dont il a besoin dans ce dossier : `Renderer`, passes, shaders avec leurs `.spv`, modèles et scènes. Si le `Renderer` d'un autre exemple convient, copie-le : chaque exemple se lit sans chercher ailleurs. Le test [`independence.rs`](tests/independence.rs) le vérifie.
3. Au début de `main`, affiche ses commandes avec `print_controls`, de [`src/lib.rs`](src/lib.rs).
4. Ajoute la fenêtre des mesures de temps, que F1 ouvre : un `StatsPanel` dans la `GuiPass`, ou `StatsOverlay` autour d'un `Renderer` sans render graph. `STATS`, de `src/lib.rs`, l'annonce dans la console.
5. Ajoute une ligne au tableau ci-dessus.

Après une modification des shaders, régénère les `.spv` (SDK Vulkan, ou paquet `glslang-tools`) :

```sh
cd oxydoras-example/examples/2001_triangle_toolkit/shaders
glslangValidator -V triangle.vert -o triangle.vert.spv
glslangValidator -V triangle.frag -o triangle.frag.spv
```

Un shader qui inclut `lighting.glsl`, `material.glsl`, `surface.glsl` ou `skinning.glsl`, comme celui de `1019_lights`, a besoin d'une option de plus, `-I`, qui donne le dossier où le chercher. Depuis la racine du dépôt :

```sh
glslangValidator -V -Ioxydoras-core/shaders oxydoras-example/examples/1019_lights/shaders/lit.frag -o oxydoras-example/examples/1019_lights/shaders/lit.frag.spv
```

Le `.spv` contient une copie de ces fichiers : après une modification dans `oxydoras-core/shaders`, recompile tous les shaders qui les incluent, avec cette même option. Pour ceux des exemples, dans un terminal Git Bash, depuis la racine du dépôt :

```sh
for shader in oxydoras-example/examples/*/shaders/*.{vert,frag}; do
    glslangValidator -V -Ioxydoras-core/shaders "$shader" -o "$shader.spv"
done
```

Il y en a aussi dans `oxydoras-core/tests/shaders` et `oxydoras-alpha/res/shaders`.
