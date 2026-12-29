# 02. À savoir

[Sommaire](README.md) · Précédent : [Structure du projet](01-structure.md) · Suivant : [Démarrage](03-demarrage.md)

Ces règles valent partout dans le moteur. Les connaître évite l'essentiel des surprises.

## Le jeu et le rendu ne se voient pas

Le jeu ne touche jamais à Vulkan, et le rendu ne sait rien des entités. Deux passages seulement les relient :

| Passage | Ce qui y passe | Quand |
| --- | --- | --- |
| `SceneView` | Où sont les objets et les caméras, quels réglages d'image | À chaque frame |
| Les files d'`Assets` | Les meshes, textures et matériaux eux-mêmes | À l'ajout, ou quand ils changent |

Pour qu'un réglage atteigne un shader, il doit donc passer par la `SceneView`. C'est le chemin que suit, par exemple, l'exposition du [tone mapping](09-effets.md#tone-mapping).

## Trois moments, trois usages

| Fonction de `GameState` | Appelée | À y faire | À ne pas y faire |
| --- | --- | --- | --- |
| `input` | 1 fois par frame | Lire les touches, bouger une caméra libre | Déplacer des entités : le mouvement serait saccadé |
| `update` | 0 à 5 fois par frame, 60 fois par seconde | Faire avancer le jeu | Lire les entrées : un appui serait raté, ou vu deux fois |
| `build_view` | 1 fois par frame | Remplir la `SceneView` | Changer l'état du jeu |

Une action du joueur traverse donc les trois : `input` retient la demande, `update` l'applique, `build_view` montre le résultat.

## Les conventions

| Sujet | Convention |
| --- | --- |
| Repère | Celui de glTF, main droite : X vers la droite, **Y vers le haut**. Sans rotation, une caméra regarde vers **-Z** |
| Unités | Mètres, secondes, radians. Les fichiers TOML sont en degrés |
| Matrices | `a_from_b` va du repère `b` au repère `a`. Les noms qui se touchent doivent être égaux : `clip_from_world * world_from_object` |
| Profondeur | Inversée : **1 tout près, 0 au plus loin**. Elle reste ainsi précise à grande distance |
| Face avant | Vus de devant, les sommets d'un triangle tournent dans le sens inverse des aiguilles d'une montre |
| Couleurs d'un `Material` | De 0 à 1, en quantité de lumière (linéaires) |
| Pixels d'une `Texture` | De 0 à 255, en sRGB, comme dans un PNG. Tels quels avec `TextureKind::Data` |

`glam` fournit les vecteurs et les matrices. Passe par `oxydoras_core::glam` : tu as ainsi la même version que le moteur.

### Linéaire ou sRGB

Un écran n'affiche pas les couleurs en proportion de la lumière. Le format sRGB suit l'écran, et les calculs de lumière demandent des valeurs linéaires. Le GPU fait la conversion tout seul, en lisant une texture `_SRGB` et en écrivant dans la fenêtre. **Un shader n'a donc jamais à convertir.**

La conséquence surprend au début : un gris linéaire de 0,5 paraît clair à l'écran. Pour un gris qui semble à mi-chemin, compte plutôt 0,2.

## Les handles

`Meshes::add`, `Textures::add` et `Materials::add` rendent un `Handle` : un simple numéro, qui se copie sans rien coûter.

- **Il ne garde pas la ressource en vie.** Rien n'est libéré tout seul : appelle `remove` quand elle ne sert plus.
- **Il ne sert qu'une fois.** Le numéro d'une ressource enlevée n'en désigne jamais une autre.
- **Un oubli se voit** : un matériau ou une texture enlevés deviennent magenta. Un mesh enlevé n'est plus dessiné.

## Plusieurs frames à la fois

Pendant que le CPU prépare une frame, le GPU dessine encore les précédentes. Il y en a `frames_in_flight`, trois par défaut. Dans un `Renderer`, ce que le CPU réécrit à chaque frame doit donc exister en autant d'exemplaires, choisis par `frame.index`. En pratique :

- les **données** passent par [`FrameArena`](07-rendu.md#framearena), qui s'en occupe ;
- les **descriptor sets** restent à ta charge : un `Vec`, avec un set par frame en vol.

## Les threads

`Application::run` occupe le thread principal, et tout Vulkan y reste. Les `Assets`, eux, se clonent et marchent dans n'importe quel thread. Le moteur a aussi son propre [thread de chargement](06-ressources.md#le-thread-de-chargement), pour lire un fichier ou calculer une texture sans arrêter le jeu.

## Les limites actuelles

Ce que core ne propose pas encore, pour ne pas le chercher :

| Absent | En attendant |
| --- | --- |
| Une passe toute faite pour dessiner la scène | Copier celle du [casse-briques](../../oxydoras-alpha/src/rendering/scene_pass.rs), la plus simple, ou celle de [`1024_transparency`](../../oxydoras-example/examples/1024_transparency/scene_pass.rs), avec les lumières, le relief et le verre. Les deux dessinent n'importe quelle `Scene`. Pour des personnages, prendre celle de [`1031_skinning`](../../oxydoras-example/examples/1031_skinning/scene_pass.rs), qui fait tout cela et plie aussi leur peau |
| Ombres | Rien de prêt. L'[occlusion ambiante](14-galerie-effets.md#occlusion-ambiante) assombrit au moins les coins |
| Images d'une taille fixe, ou plus grandes que la fenêtre, dans le render graph | Rien : elles viendront avec les ombres. Pour plus petit, [`create_reduced_image`](08-render-graph.md#les-images) |
| Libérer tout seul ce qui ne sert plus | Appeler [`remove`](06-ressources.md#libérer) |
| Une interface pour le joueur | Rien : `GuiPass` est faite pour le débogage |
| Des bruitages enregistrés, un WAV par exemple | Les écrire en [Strudel](../oxydoras-ext-strudel/02-sons-et-effets.md#écrire-un-bruitage) |
| Une fenêtre et du son ailleurs que sous Windows | Les tests tournent sous Linux, sans fenêtre et en silence |

Le [programme](../feuille-de-route/programme.md) dit dans quel ordre le reste arrive.
