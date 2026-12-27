# Exemples d'Oxydoras

De petits programmes complets, pour apprendre à se servir du moteur. Chacun ouvre une fenêtre et montre une fonctionnalité. Les [tests](../oxydoras-vulkan/tests/README.md), eux, vérifient chaque brique séparément, sans fenêtre.

| Exemple | Couche | Ce qu'il montre |
| --- | --- | --- |
| `000_triangle_binding` | binding | Un triangle avec les fonctions de Vulkan seules, pour voir tout ce que le moteur fait à ta place |
| `001_triangle_toolkit` | toolkit | Un triangle avec `Context`, `SwapChain` et `Pipeline` : deux frames en vol, `acquire`, `submit`, `present`, changement de taille et fenêtre réduite |
| `002_triangle_core` | core | Le même triangle avec `Application` : il reste à écrire un `GameState`, que la touche Échap ferme, et un `Renderer`. La forme vient de `Mesh::triangle` |
| `003_cubes` | core | Un monde en 3D : une caméra libre, sa matrice envoyée au shader à chaque frame, la profondeur, et 49 fois `Mesh::cube` en un seul appel |
| `004_solar_system` | core | Une `Scene` d'entités qui se suivent : un soleil, une planète et sa lune, que la touche H cache ensemble. Son `Renderer` dessine n'importe quelle `SceneView` |
| `005_scene_file` | core | Un mech décrit dans un fichier TOML, que la touche R relit sans fermer le jeu. Son `Renderer` est celui de `004` |
| `006_meshes` | core | Un terrain créé avec `Mesh::terrain`, dont le jeu choisit la hauteur, et que la touche Espace remplace. Son `Renderer` est celui de `004` |
| `007_indirect_draw` | core | 5 000 rochers tous différents, dessinés avec une seule commande. Avec ` -- direct`, il en faut 5 000 : la console donne le dessin vraiment utilisé, et le temps du CPU et du GPU. Son `Renderer` est celui de `004` |
| `008_materials` | core | Une place où beaucoup d'objets partagent quelques matériaux : la touche Espace repeint tous les murs d'un coup. Son `Renderer` est celui de `004` |
| `009_textures` | core | Une cour avec des pavés, des briques et du bois, dont le jeu calcule les textures : la touche Espace change les briques. Son `Renderer` est celui de `004` |
| `010_render_graph` | core | Un village dessiné en trois passes : la scène, puis deux effets de core : ses contours et une vieille photo |
| `011_hdr` | core | Quatre lampes de plus en plus fortes, dessinées en HDR : la touche Espace change la courbe qui ramène la lumière à l'écran, R et F changent l'exposition |
| `012_debug_gui` | core | La galerie de `011`, avec un panneau Dear ImGui pour régler le rendu pendant que le jeu tourne |
| `013_stats` | core | Une foule de boules, dont un curseur change le nombre, et la fenêtre du moteur qui montre où passe le temps d'une image, sur le CPU et le GPU |
| `014_scene_inspector` | core | Le mech de `005`, avec la fenêtre du moteur qui montre l'arbre des entités et permet de les modifier pendant que le jeu tourne |
| `015_pass_switches` | core | Le village de `010`, avec une case à cocher par passe du render graph, pour voir ce que chaque effet apporte et ce qu'il coûte |

Les numéros vont du plus simple au plus évolué. Pour écrire ton propre programme, pars du dernier. La [documentation d'`oxydoras-vulkan`](../doc/oxydoras-vulkan/README.md) explique chaque objet, et celle d'[`oxydoras-core`](../doc/oxydoras-core/README.md) le moteur et ses effets.

## Lancer un exemple

Il faut Windows, car le binding ne sait pas encore créer de surface ailleurs, et un pilote Vulkan 1.3.

```sh
cargo run -p oxydoras-example --example 015_pass_switches
```

Au démarrage, chaque exemple affiche ses commandes dans la console : les touches, la souris et les options de lancement.

Les exemples activent les validation layers, fournies par le [SDK Vulkan](https://vulkan.lunarg.com/). Sans le SDK, ajoute `--release` : tous s'en passent alors, sauf `000_triangle_binding`.

## Ajouter un exemple

Règle du projet : une nouvelle fonctionnalité du moteur, un nouvel exemple. Le code est en anglais, les commentaires et la documentation en français.

1. Crée un dossier avec le numéro suivant, comme `examples/002_my_topic/main.rs` : cargo le trouve tout seul. Les exemples existants gardent leur numéro.
2. Mets ses shaders dans le même dossier, `.spv` compris, pour qu'il se lise sans chercher ailleurs. Seule exception : si le `Renderer` d'un autre exemple convient sans rien changer, comme dans `005_scene_file`.
3. Au début de `main`, affiche ses commandes avec `print_controls`, de [`src/lib.rs`](src/lib.rs).
4. Ajoute une ligne au tableau ci-dessus.

Après une modification des shaders, régénère les `.spv` (SDK Vulkan, ou paquet `glslang-tools`) :

```sh
cd oxydoras-example/examples/001_triangle_toolkit/shaders
glslangValidator -V triangle.vert -o triangle.vert.spv
glslangValidator -V triangle.frag -o triangle.frag.spv
```
