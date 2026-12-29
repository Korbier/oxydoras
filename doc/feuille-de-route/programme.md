# Programme

[Sommaire](README.md)

Ce qu'on fait ensuite, dans l'ordre, et ce qu'on reprend de l'ancien moteur (branche `import-old-code`). Écrit le 26 décembre 2026, quand `oxydoras-core` a affiché son premier triangle. Les fiches expliquent le comment ; cette page dit le quand.

## Où on en est

Les jalons J1 à J10 sont finis. Le dernier, [les squelettes et les animations](#j10--du-mouvement-fait), est plus bas. Reste J11, [beaucoup d'objets](14-dessin-indirect.md). La musique, qui n'était pas prévue, a sa [fiche](16-musique.md), et elle est faite aussi.

J1 : erreurs, configuration, entrées, horloge à pas fixe, pile d'états, fenêtre, boucle et présentation, avec l'exemple `1002_triangle_core`.

J2 : un `GameState` remplit une `SceneView`, que le `Renderer` reçoit avec chaque frame. La scène peut avoir plusieurs caméras, dont une principale. Le `Renderer` écrit ce qui change à chaque frame dans une `FrameArena`, et reçoit une image de profondeur. L'exemple `1003_cubes` réunit le tout.

J3 : les entités du jeu sont dans une `Scene`, avec bevy_ecs. Elles peuvent avoir un parent et le suivre, et se décrire dans un fichier TOML. Les exemples `1004_solar_system` et `1005_scene_file` le montrent.

J4, des objets, est fini : voir [plus bas](#j4--des-objets-fait). J9, [plusieurs passes](#j9--plusieurs-passes-fait), a été avancé et il est fini aussi. J5, [le tableau de bord](#j5--un-tableau-de-bord-fait), est fini lui aussi. J6, [la lumière](#j6--la-lumière-fait), et J7, [les vrais modèles](#j7--les-vrais-modèles-fait), aussi. J8, [le chargement sans accroc](#j8--sans-accroc-fait), l'est maintenant.

## J2 : un monde en 3D (fait)

Quatre morceaux, chacun dans sa PR, avec ses tests.

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. Caméra** (fait) | `Camera`, `Projection`, `Cameras` et une caméra libre au clavier et à la souris | `camera.rs`, `projection.rs`, `fps_camera_controller.rs` | Position et angles, au lieu de `eye` et `center`. La taille de la fenêtre ne passe plus par l'état |
| **2. Vue de scène** (fait) | `GameState::build_view`, `blocks_render_below`, et la vue transmise au `Renderer` | `build_views`, `SceneView` | Seulement la caméra pour commencer. Pas d'`Entity` dedans : le rendu ne connaît pas l'ECS |
| **3. Données par frame** (fait) | `FrameArena` : un buffer par frame en vol, rempli à la suite | `FrameInFlightManager`, `WorldUniform` | Un seul buffer, au lieu d'un par sorte de donnée |
| **4. Profondeur** (fait) | L'image de profondeur, recréée avec la fenêtre, et l'exemple `1003` : des cubes et une caméra libre | `PASS_RESOURCE_DEPTH`, `resize` | Tenue par le moteur, sans attendre le render graph |

Les morceaux 1 et 2 se testent sans GPU, les 3 et 4 avec lavapipe.

**Corrigé au passage**, vu en lisant l'ancien code :

- La caméra bouge dans `input`, donc à chaque image, mais elle est interpolée comme si elle bougeait à chaque pas de simulation. Au-dessus de 60 images par seconde, elle prend du retard, puis le rattrape à chaque pas. Une caméra libre n'est plus interpolée.
- `create_view` interpole la matrice de vue, mais pas `camera_position` : les reflets sont calculés depuis un autre point que l'image. La vue contient maintenant la caméra elle-même, d'où viennent les deux.
- Pendant une pause, l'horloge tourne encore et `build_views` continue d'interpoler le jeu arrêté : il tremble entre ses deux dernières positions. Un état arrêté reçoit maintenant toujours 1.

**Mis de côté** : la place de chaque caméra à l'écran, pour un écran partagé ou une petite vue dans un coin. On y reviendra avec le prototype de jeu qui en a besoin.

## J3 : une scène (fait)

Trois morceaux, chacun dans sa PR, avec ses tests.

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. Entités et hiérarchie** (fait) | `Scene`, `Transform`, le lien `ChildOf` de bevy_ecs, `WorldTransforms` | `Scene`, `TransformComponent` et son interpolation | Une entité peut avoir un parent et le suit. Le moteur retient lui-même la place précédente. Le jeu ajoute ses systèmes à la scène |
| **2. Des entités à l'écran** (fait) | `Appearance`, une forme et une couleur ; la liste des objets dans `SceneView` ; `Hidden`, qui cache une entité et ses enfants ; l'exemple `1004_solar_system` | `ModelObject`, `VisibilityComponent` | Pas d'`Entity` dans la vue. Une entité cachée n'y est pas |
| **3. Fichier de scène** (fait) | `SceneFile`, qui lit une scène en TOML, et l'exemple `1005_scene_file` : un mech | `SceneFile`, `SceneLoader` | Une entité peut avoir un nom et citer son parent. Toutes partent d'une racine : la détruire quitte la scène. Une erreur dit quoi corriger, et où |

Les morceaux 1 et 3 se testent sans GPU. Les exemples ont besoin de Windows.

**Attendent leur jalon** : les lumières (J6), les modèles et leurs matériaux (J7), les animations (J10). Avec elles, l'inspecteur montrera les lumières et changera d'animation. C'est fait depuis.

**Corrigé au passage**, vu en lisant l'ancien code :

- `Scene::update` retient la place précédente des entités, mais c'est au jeu de l'appeler avant de les déplacer. Dans l'autre ordre, les deux places sont égales et l'interpolation ne fait plus rien. `Scene::update` fait maintenant les deux, dans le bon ordre.
- `VisibilityComponent::default()` cache l'entité, alors qu'une entité sans ce composant est visible.
- Un modèle inconnu dans le fichier de scène arrête le programme avec `panic!`, et un matériau inconnu est ignoré sans rien dire.
- `SceneCommandExecutor` applique les commandes de la dernière à la première : cacher puis montrer une entité la laisse cachée.

Les deux premiers concernent les morceaux 1 et 2, le troisième le morceau 3, le dernier J5.

## J4 : des objets (fait)

Les choix de chaque morceau sont expliqués à Stéphane avant de l'écrire, et c'est lui qui décide.

Quatre morceaux, chacun dans sa PR, avec ses tests.

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. Les meshes** (fait) | `Handle`, `Meshes` côté jeu, `GpuMeshes` côté rendu, et l'exemple `1006_meshes` | Handles typés, numéros jamais réutilisés | Tous les meshes sont dans deux grands buffers, au lieu de deux par mesh |
| **2. Le dessin indirect** (fait) | `GpuMeshes::draw` : une commande pour tous les objets, et le repli si le GPU ne sait pas le faire. L'exemple `1007_indirect_draw` | `IndirectCommands`, `IndirectBatch`, la limite `maxDrawIndirectCount` | Avancé de J11, où restent les 10 000 objets et le culling |
| **3. Les matériaux** (fait) | `Material`, dans un seul storage buffer que chaque objet cite par un numéro. L'exemple `1008_materials` | `GpuMaterial` | Remplace la couleur d'`Appearance` |
| **4. Les textures** (fait) | `Texture`, dans un tableau bindless où chaque matériau cite la sienne par un numéro. L'exemple `1009_textures` | `BindlessRegistry` | `UPDATE_UNUSED_WHILE_PENDING` dans toolkit |

**Pourquoi avancer le dessin indirect** : une commande indirecte ne peut pas changer de buffer. Dans l'ancien moteur, chaque mesh avait les siens, donc il fallait presque un appel par mesh. Avec les buffers partagés, un seul suffit.

**Le trajet d'un mesh.** Le jeu et le rendu ne partagent rien : le mesh part dans une file, que le `Renderer` vide au début de chaque frame. Un thread de chargement pourra remplir la même file (J8). Pour l'instant, tout ce qui arrive est copié dans la frame, quelle que soit sa taille : le budget par frame vient aussi en J8.

**Où vit le dessin indirect.** Décidé par Stéphane le 26 décembre 2026 : dans core. Un `Renderer` donne la liste de ses meshes à `GpuMeshes::draw`, et core s'occupe des commandes, de `maxDrawIndirectCount` et du repli. `renderer.enable_indirect_draw = false`, dans la configuration, revient au dessin direct pour comparer.

**Le staging.** Décidé par Stéphane le 26 décembre 2026 : séparé de `FrameArena` avant les textures, sans attendre J8. L'arène garde ainsi la taille d'une frame ordinaire. Pour l'instant, `RenderFrame::staging` grandit selon les besoins, puis rend sa mémoire. J8 lui donnera une taille fixe, qui sera le budget de la frame.

**Décrire un matériau.** Décidé par Stéphane le 26 décembre 2026 : une structure à champs fixes, au lieu de la liste de propriétés de l'ancien moteur. `metallic` et `roughness` sont envoyés au GPU, mais ne se verront qu'avec la lumière (J6).

**Les textures.** Le jeu fournit des pixels et reçoit un `Handle<Texture>`, à mettre dans un `Material`. Les mipmaps sont calculés sur le CPU, dans `Textures::add`. Le GPU doit proposer le bindless, sinon le moteur refuse de démarrer. Lire un PNG attend J7. Les textures qui ne sont pas des couleurs, comme les normal maps, sont venues avec J6.

**Libérer un mesh.** Décidé par Stéphane le 26 décembre 2026 : à la main, avec `Meshes::remove`, comme `unload_mesh` dans l'ancien moteur. Un handle reste ainsi un simple numéro, qui se copie.

## J9 : plusieurs passes (fait)

Avancé avant J5 par Stéphane le 26 décembre 2026 : imgui devient une passe de plus, au lieu d'être branché à la main puis déplacé. Les jalons gardent leur numéro, seul l'ordre change.

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. Le render graph** (fait) | `RenderGraph`, le trait `Pass`, les images temporaires, `FullScreenPass` avec ses effets `outline` et `old_photo`, et l'exemple `1010_render_graph` | Passes en objets, lectures et écritures déclarées, `RenderGraphRegistry` | Pas de tri. Le graphe appelle lui-même `begin_rendering` |
| **2. HDR et tone mapping** (fait) | `HDR_FORMAT`, `FullScreenPass::tone_mapping`, `SceneView::tone_mapping` et l'exemple `1011_hdr` | Rien : il n'avait pas de HDR | La lumière peut dépasser 1 sans être coupée |

**La forme des passes.** Décidé par Stéphane le 26 décembre 2026 : des objets `Pass`, exécutés dans l'ordre où ils sont ajoutés. Le but est que core propose des passes réutilisables d'un projet à l'autre : interface de débogage, HDR, etc.

**Ce que les passes se partagent.** L'ancien `PassContext` contenait tous les services, et chaque passe dépendait de tous. Ici, le jeu choisit un type `S`, avec ses meshes et ses textures, et chaque passe le reçoit. Une passe du moteur accepte n'importe quel `S` : elle ne peut rien supposer du jeu.

**La courbe du tone mapping.** Décidé par Stéphane le 26 décembre 2026 : core propose les trois, Reinhard, ACES et Neutral, et chaque jeu choisit. Le choix et l'exposition sont dans la `SceneView`, pour que le jeu puisse les changer en cours de partie. Neutral sert quand le jeu ne choisit rien.

## J5 : un tableau de bord (fait)

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. L'interface** (fait) | `GuiPass`, `SceneView::frame`, le texte tapé dans `InputView`, et l'exemple `1012_debug_gui` | `ImguiPass`, qui reçoit les panneaux et ne voit que la vue ; les commandes | Les commandes passent par un canal créé par le jeu, au lieu d'`execute_commands` |
| **2. Les mesures de temps** (fait) | `StatService`, `Stats`, le temps de chaque passe sur le GPU, `stats_window`, et l'exemple `1013_stats` | `stat_service` et ses `scoped_timer`, le panneau des temps | Le temps du GPU, la pire image de la seconde. Une somme par mesure, au lieu de 60 secondes d'historique relues à chaque image |
| **3. L'inspecteur de scène** (fait) | `SceneInspector`, `SceneView::entities`, `SceneEdit`, et l'exemple `1014_scene_inspector` | `SceneInspectorBuilder`, ses cases pour cacher et sa liste de matériaux | Un arbre au lieu de tableaux. La place, la rotation et la taille se modifient aussi. La scène n'est décrite que si l'inspecteur est ouvert |
| **4. Couper une passe** (fait) | `SceneView::disabled_passes`, `passes_window`, et l'exemple `1015_pass_switches` | Rien | |

**La bibliothèque.** Décidé par Stéphane le 26 décembre 2026 : `dear-imgui-rs`, un Dear ImGui récent avec des panneaux ancrables. Sa version est fixée dans `oxydoras-core/Cargo.toml`.

**Une passe comme une autre.** Décidé par Stéphane le 26 décembre 2026 : le moteur ne sait pas qu'imgui existe. Le jeu donne ses panneaux à `GuiPass::new`. Ils lisent la `SceneView`, où le moteur ajoute le temps écoulé et les entrées, que toute passe peut lire.

**Changer le jeu depuis un panneau.** Le panneau envoie une commande dans un canal, et l'état la lit au début de la frame suivante. Chaque jeu écrit son enum : `SceneCommand` était dans core, et une commande propre à un jeu obligeait à y toucher. Depuis le 28 décembre 2026, le canal est un `command_channel` de core, qui laisse des traces ; `value_channel` fait le sens inverse.

**Le clavier et la souris.** Le jeu les reçoit aussi quand ils servent à un panneau, comme dans l'ancien moteur. Le panneau peut le dire à l'état, par le canal.

**Mesurer le temps.** Décidé par Stéphane le 26 décembre 2026 : un `StatService` avec des chronomètres nommés, comme dans l'ancien moteur, plutôt que les `span` de `tracing`. Les résultats arrivent dans `SceneView::frame`, une fois par seconde. Les jauges et les compteurs de l'ancien service, comme la mémoire utilisée, attendent d'avoir quelque chose à compter.

**Ce que montre l'inspecteur.** Décidé par Stéphane le 26 décembre 2026 : l'arbre des entités, avec les composants du moteur. Ceux du jeu n'y sont pas, mais pourront s'ajouter. Le panneau renvoie un `SceneEdit`, que le jeu met dans son propre enum et donne à `Scene::apply` : le canal reste celui du jeu.

**Couper une passe.** Le graphe n'est pas reconstruit. À la place d'un effet coupé, il recopie l'image que l'effet devait lire : les passes suivantes, dont les pipelines attendent un format précis, ne voient pas la différence. Une passe qui ne transforme pas une image ne dessine rien. L'état choisit les passes, par leur nom, et la vue les donne au graphe, comme pour le tone mapping.

## J6 : la lumière (fait)

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. Les lumières** (fait) | `Light`, `push_lighting`, `lighting.glsl`, et l'exemple `1019_lights` | Les trois sortes de lumières, Blinn-Phong, la conversion du métal et de la rugosité | Un composant et un buffer au lieu de trois. Un seul ambiant pour la scène, au lieu d'un par lumière. Le reflet d'une surface lisse est plus fort |
| **2. Les outils** (fait) | Les lumières dans le fichier de scène et dans l'inspecteur, et l'exemple `1020_night_scene` | `Lights` dans `scene_file.rs`, les tableaux de l'inspecteur | Une lumière s'écrit dans son entité, au lieu de trois listes à part. Une valeur inutile est refusée |
| **3. Le relief** (fait) | Les normal maps : une tangente par sommet, `TextureKind`, `mapped_normal`, et l'exemple `1021_normal_maps` | La matrice `tbn` du shader | MikkTSpace calcule les tangentes, au lieu d'une formule maison |

Décidé par Stéphane le 28 décembre 2026, pour le premier morceau :

- **La place d'une lumière** est celle de son entité, dans `Transform`, au lieu d'être dans le composant. Un phare suit ainsi son mech.
- **L'atténuation** suit `1 / distance²`, avec une portée, au lieu de trois coefficients.
- **Le calcul** est dans un fichier GLSL de core, que le shader du jeu inclut. Le jeu garde sa passe.

Et pour le deuxième :

- **Dans le fichier**, une lumière s'écrit dans son entité, et l'ambiant en haut du fichier.
- **L'inspecteur** règle tout, sans rien enregistrer.
- **Le métal, la rugosité et la lumière émise** s'écrivent aussi dans le fichier, pour que les lumières aient quelque chose à montrer.

Et pour le troisième :

- **La tangente** est dans chaque sommet, qui passe de 32 à 48 octets, au lieu d'être recalculée à chaque pixel.
- **MikkTSpace**, la méthode de Blender, la calcule quand le mesh ne la donne pas.
- **La texture** dit elle-même si elle contient des couleurs ou des nombres.

## J7 : les vrais modèles (fait)

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. Lire un modèle** (fait) | `ModelFile`, `Model`, et l'exemple `1022_models` | La lecture des primitives, les crates `gltf` et `image` | Les `.glb` et les images embarquées sont lus. Un mesh cité par dix nœuds n'est lu qu'une fois. Une primitive sans matériau n'emprunte plus celui d'une autre |
| **2. Les textures manquantes** (fait) | Métal, rugosité, occlusion, émission, `material.glsl`, et l'exemple `1023_surface_textures` | La fusion de l'occlusion, de la rugosité et du métal en une texture | Le métal de la texture est lu : l'ancien shader ne prenait que celui du matériau. Deux images de tailles différentes gardent les détails de la plus grande |
| **3. La transparence** (fait) | Découpe, verre, matériaux à deux faces, objets en miroir, avec `Transparency`, `SortedObjects`, et l'exemple `1024_transparency` | `alpha_cutoff` | La passe transparente n'était jamais utilisée. Les vitres sont triées à chaque frame |

Décidé par Stéphane le 28 décembre 2026, pour le premier morceau :

- **Un nœud** devient une entité, au lieu de rester dans un `NodeTree` à part de la scène.
- **Le chargement** bloque le jeu. Le thread est venu en J8 : `ModelFile::load` ne touchait déjà ni au GPU, ni à la scène.
- **Un fichier imparfait** est refusé si le modèle serait faux. Une image illisible devient magenta.

Et pour le deuxième, le même jour :

- **Une seule texture** contient l'occlusion, la rugosité et le métal, comme dans l'ancien moteur.
- **`material.glsl`** déclare et lit les matériaux dans le shader, au lieu d'une copie dans chacun.

Et pour le troisième, toujours le même jour :

- **Le tri** des objets opaques et transparents est dans core, avec `SortedObjects`, et non dans la passe du jeu.
- **Les faces** à montrer sont choisies par une commande avant chaque dessin : deux pipelines suffisent, au lieu de six.

## J8 : sans accroc (fait)

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. L'envoi par morceaux** (fait) | `renderer.upload_budget`, `AssetState`, `Assets::progress`, `loading_window` et l'exemple `1025_streaming` | L'état de chaque ressource, les textures envoyées par lignes | Un budget en octets, au lieu de 5 demandes par frame. Les meshes sont découpés aussi |
| **2. Le thread de chargement** (fait) | Lire un fichier ou générer une ressource sans bloquer le jeu, avec `declare`, `request`, `Model::declare_file`, et l'exemple `1026_endless_world` | `AssetLoader` | Le handle retient une recette, un chemin ou une fonction, au lieu de garder les données en RAM |
| **3. Les demandes et leurs priorités** (fait) | Un objet visible réclame ce qui lui manque. `Priority`, `request_with`, `Scene::request` et son `LoadingGroup`, et l'exemple `1027_level` | `request_mesh`, `request_material` | Cinq priorités, données par la distance ou imposées par le jeu. Une pièce entière se demande d'un coup |

Décidé par Stéphane le 28 décembre 2026 :

- **Qui déclenche** : les deux. Un écran de chargement prépare ce qui va être affiché, puis le dessin peut réclamer le reste à la volée, par exemple pour un niveau généré.
- **En attendant**, un objet incomplet n'est pas dessiné. Un matériau déjà visible garde son ancien contenu.
- **Un seul handle** par ressource, côté CPU comme GPU, et un état à lire en temps réel pour chaque étape.

Et pour le thread, le même jour :

- **Un modèle glTF** se pose avant d'être lu : sa racine est vide, et se remplit à l'arrivée du fichier.
- **Un seul thread** de chargement.
- **Un échec** n'arrête pas le jeu : du magenta pour une texture, rien pour un mesh ou un modèle, l'état `Failed` et un message dans les journaux.

Et pour les demandes, toujours le même jour :

- **Charger une pièce** ou un niveau entier d'abord, puis le reste à la demande.
- **Cinq priorités**, pour les demandes du dessin comme pour celles du jeu. La distance les donne par défaut, et le jeu peut imposer la sienne pour faire passer une ressource devant les autres.

Pas encore fait : libérer tout seul ce qui ne sert plus. Le jeu le fait toujours à la main, avec `remove`.

## J10 : du mouvement (fait)

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. Jouer une animation** (fait) | `Animation`, `AnimationPlayer` et l'exemple `1030_animations` | Les trois interpolations, l'avance à pas fixe | L'animation écrit dans le `Transform` des entités, au lieu de matrices à part dans `AnimationPlayerComponent` |
| **2. Le squelette** (fait) | `Skeleton`, `skinning.glsl` et l'exemple `1031_skinning` : les os, leurs poids, et la peau déformée dans le vertex shader | `Skin`, `JointUniform` : les os de tous les personnages dans un seul buffer | Les os et les poids dans un buffer à part, au lieu de `Vertex` |
| **3. Le fondu** (fait) | `AnimationPlayer::fade` et l'exemple `1032_character` : passer d'une animation à l'autre sans saut, et en changer dans l'inspecteur | L'inspecteur changeait déjà d'animation | Le fondu est nouveau |

Décidé par Stéphane le 29 décembre 2026 :

- **Une animation** est désignée par son nom, au lieu de `clip_index` : un numéro peut changer quand on exporte de nouveau le modèle.
- **Le jeu a le dernier mot** sur chaque nœud : l'animation passe avant ses systèmes.
- **Les os et les poids** sont dans un buffer réservé aux meshes qui ont un squelette, que le vertex shader lit lui-même. Un seul pipeline dessine donc les murs et les personnages.

## Ensuite

| Jalon | Ce que l'ancien moteur apporte | Ce qui est à écrire ou à revoir |
| --- | --- | --- |
| **J9. Plusieurs passes** (fait) | Render graph, barrières calculées | HDR et tone mapping |
| **J5. Un tableau de bord** (fait) | Passe imgui, inspecteurs, mesures de temps | La capture des entrées, le texte tapé, le coût des statistiques |
| **J6. La lumière** (fait) | Blinn-Phong, trois sortes de lumières, normal maps | Peu de chose |
| **J7. De vrais modèles** (fait) | Lecture glTF, mipmaps sur le CPU | Les `.glb` et les images embarquées |
| **J8. Sans accroc** (fait) | Thread de chargement, file d'envoi | Un budget en octets, au lieu d'un nombre de demandes |
| **J10. Du mouvement** (fait) | Squelettes, animations, skinning | Peu de chose |
| **J11. Beaucoup d'objets** | | Le culling |

## Où reviennent les modules de l'ancien moteur

Les services de l'ancien moteur faisaient chacun plusieurs métiers. Le programme les sépare : un ancien module revient donc souvent en plusieurs fois, sous d'autres noms. Les noms des jalons à venir sont ceux des fiches et peuvent encore changer.

| Ancien module | Son métier | Dans le nouveau moteur | Quand |
| --- | --- | --- | --- |
| `window_service` | Fenêtre et boucle | `application` | J1 (fait) |
| `input_service` | Clavier et souris | `input::{Input, InputView}` | J1 (fait) |
| `config_service` | Configuration | `application::config::EngineConfig` | J1 (fait) |
| `frame_in_flight_manager`, `uniforms` | Données de chaque frame | `rendering::{Presenter, FrameArena}` | J1 et J2 (fait) |
| `asset_service` : `HandleProvider` | Désigner une ressource par un numéro | `Handle` | J4 (fait) |
| `gpu_resource_manager` : meshes et matériaux | Les ranger sur le GPU et les retrouver | `GpuMeshes`, de grands buffers partagés, et `GpuMaterials` | J4 (fait) |
| `gpu_resource_manager` : `BindlessRegistry` | Toutes les textures dans un tableau | `DescriptorSetLayout::bindless` de toolkit, et `GpuTextures` | J4 (fait) |
| `gpu_resource_manager` : destruction différée | Attendre le GPU avant de détruire | Chaque collection (`GpuMeshes`, `GpuTextures`, `GpuMaterials`) garde ce qu'elle remplace jusqu'à la fin de la frame | J4 (fait) |
| `stat_service`, `imgui_pass` | Mesures et inspecteurs | `application::stats`, `GuiPass` et `rendering::debug` | J5 (fait) |
| `asset_service` : `AssetLoader`, `AssetCacheByPath` | Lire le glTF et les textures, sans relire deux fois un fichier | `ModelFile` et `Model`. Le jeu garde le `Model` pour ne pas relire | J7 (fait) |
| `asset_service` : le thread | Fichier vers RAM sans bloquer le jeu | `declare` et `request`, et le thread de `loader.rs` | J8 (fait) |
| `gpu_resource_manager` : `UploadContext` et sa file | RAM vers GPU, quelques morceaux par frame | `Staging`, et un budget en octets, `renderer.upload_budget` | J8 (fait) |
| `render_graph` | Enchaîner les passes | `RenderGraph` | J9 (fait) |

## À décider, et quand

Décidé le 26 décembre 2026 : une géométrie partagée, pour le dessin indirect, et pas de tri des passes du render graph.

Chaque question attend son jalon.

| Avant | Question | Ancien moteur | Mon conseil |
| --- | --- | --- | --- |
| J5 | Quel crate imgui ? | `imgui` 0.12 | `dear-imgui-rs`, car `imgui` n'est presque plus entretenu. Choisi par Stéphane le 26 décembre 2026 |
