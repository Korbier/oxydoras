# Programme

[Sommaire](README.md)

Ce qu'on fait ensuite, dans l'ordre, et ce qu'on reprend de l'ancien moteur (branche `import-old-code`). Écrit le 26 décembre 2026, quand `oxydoras-core` a affiché son premier triangle. Les fiches expliquent le comment ; cette page dit le quand.

## Où on en est

Les jalons J1 et J2 sont finis.

J1 : erreurs, configuration, entrées, horloge à pas fixe, pile d'états, fenêtre, boucle et présentation, avec l'exemple `002_triangle_core`.

J2 : un `GameState` remplit une `SceneView`, que le `Renderer` reçoit avec chaque frame. La scène peut avoir plusieurs caméras, dont une principale. Le `Renderer` écrit ce qui change à chaque frame dans une `FrameArena`, et reçoit une image de profondeur. L'exemple `003_cubes` réunit le tout.

La suite est J3, une scène : voir [plus bas](#ensuite).

## J2 : un monde en 3D (fait)

Quatre morceaux, chacun dans sa PR, avec ses tests.

| Morceau | Ce qu'on ajoute | Repris de l'ancien moteur | Ce qui change |
| --- | --- | --- | --- |
| **1. Caméra** (fait) | `Camera`, `Projection`, `Cameras` et une caméra libre au clavier et à la souris | `camera.rs`, `projection.rs`, `fps_camera_controller.rs` | Position et angles, au lieu de `eye` et `center`. La taille de la fenêtre ne passe plus par l'état |
| **2. Vue de scène** (fait) | `GameState::build_view`, `blocks_render_below`, et la vue transmise au `Renderer` | `build_views`, `SceneView` | Seulement la caméra pour commencer. Pas d'`Entity` dedans : le rendu ne connaît pas l'ECS |
| **3. Données par frame** (fait) | `FrameArena` : un buffer par frame en vol, rempli à la suite | `FrameInFlightManager`, `WorldUniform` | Un seul buffer, au lieu d'un par sorte de donnée |
| **4. Profondeur** (fait) | L'image de profondeur, recréée avec la fenêtre, et l'exemple `003` : des cubes et une caméra libre | `PASS_RESOURCE_DEPTH`, `resize` | Tenue par le moteur, sans attendre le render graph |

Les morceaux 1 et 2 se testent sans GPU, les 3 et 4 avec lavapipe.

**Corrigé au passage**, vu en lisant l'ancien code :

- La caméra bouge dans `input`, donc à chaque image, mais elle est interpolée comme si elle bougeait à chaque pas de simulation. Au-dessus de 60 images par seconde, elle prend du retard, puis le rattrape à chaque pas. Une caméra libre n'est plus interpolée.
- `create_view` interpole la matrice de vue, mais pas `camera_position` : les reflets sont calculés depuis un autre point que l'image. La vue contient maintenant la caméra elle-même, d'où viennent les deux.
- Pendant une pause, l'horloge tourne encore et `build_views` continue d'interpoler le jeu arrêté : il tremble entre ses deux dernières positions. Un état arrêté reçoit maintenant toujours 1.

**Mis de côté** : la place de chaque caméra à l'écran, pour un écran partagé ou une petite vue dans un coin. On y reviendra avec le prototype de jeu qui en a besoin.

## Ensuite

| Jalon | Ce que l'ancien moteur apporte | Ce qui est à écrire ou à revoir |
| --- | --- | --- |
| **J3. Une scène** | Composants bevy_ecs, interpolation des positions, fichier de scène en TOML | La hiérarchie entre entités |
| **J4. Des objets** | Handles typés, bindless, destruction différée | `UPDATE_UNUSED_WHILE_PENDING` dans toolkit |
| **J5. Un tableau de bord** | Passe imgui, inspecteurs, mesures de temps | La capture des entrées, le texte tapé, le coût des statistiques |
| **J6. La lumière** | Blinn-Phong, trois sortes de lumières, normal maps | Peu de chose |
| **J7. De vrais modèles** | Lecture glTF, mipmaps sur le CPU | Les `.glb` et les images embarquées |
| **J8. Sans accroc** | Thread de chargement, file d'envoi | Un budget en octets, au lieu d'un nombre de demandes |
| **J9. Plusieurs passes** | Render graph, barrières calculées | HDR et tone mapping |
| **J10. Du mouvement** | Squelettes, animations, skinning | Peu de chose |
| **J11. Beaucoup d'objets** | Dessin indirect | Le culling |

## À décider, et quand

Rien ne bloque J2 ni J3. Chaque question attend son jalon.

| Avant | Question | Ancien moteur | Mon conseil |
| --- | --- | --- | --- |
| J4 | Où ranger les meshes ? | Un vertex et un index buffer par mesh | Une géométrie partagée : le dessin indirect en devient plus simple |
| J5 | Quel crate imgui ? | `imgui` 0.12 | `dear-imgui-rs`, car `imgui` n'est presque plus entretenu |
| J9 | Trier les passes automatiquement ? | Oui | Non, l'ordre d'écriture suffit avec une seule queue |
