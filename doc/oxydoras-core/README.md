# Documentation d'oxydoras-core

`oxydoras-core` est le moteur : la fenêtre, la boucle de jeu, les entrées, la scène, les ressources, le rendu et le son. Cette documentation s'adresse à qui veut **faire un jeu avec** : comment le crate est rangé, ce qu'il faut savoir avant de commencer, et un exemple pour chaque partie.

Tu débutes ? Le tutoriel [Ton premier jeu](../premier-jeu.md) construit un petit jeu pas à pas, et ces pages en expliquent ensuite chaque morceau. Un mot t'échappe ? Il est dans le [glossaire](../glossaire.md).

Tu veux seulement voir une fenêtre ? La page [Démarrage](03-demarrage.md) contient un programme complet. Tu cherches ce que le moteur sait faire à une image ? Va directement aux [effets](09-effets.md), ou à leur [galerie](14-galerie-effets.md).

## Sommaire

| Page | Ce qu'elle couvre |
| --- | --- |
| [01. Structure du projet](01-structure.md) | Les modules, le trajet d'une frame, où trouver et où ajouter quoi |
| [02. À savoir](02-a-savoir.md) | Les règles valables partout : le jeu et le rendu séparés, les unités, les handles, les limites actuelles |
| [03. Démarrage](03-demarrage.md) | `Application`, `EngineConfig`, un premier programme |
| [04. Boucle, états et entrées](04-boucle-et-etats.md) | `GameState`, `FrameClock`, `InputView` |
| [05. Scène et caméras](05-scene.md) | `Scene`, `Transform`, `Appearance`, `Light`, `SceneFile`, `Cameras` |
| [06. Ressources](06-ressources.md) | `Assets`, `Mesh`, `Texture`, `Material`, `Handle` : les créer, les charger sans arrêter le jeu, choisir lesquelles passent d'abord |
| [07. Rendu](07-rendu.md) | `Renderer`, `RenderFrame`, `FrameArena`, `GpuMeshes`, `SortedObjects`, `GpuTextures`, `GpuMaterials`, les lumières dans un shader |
| [08. Render graph](08-render-graph.md) | `RenderGraph`, `Pass` : enchaîner plusieurs passes |
| [09. Effets](09-effets.md) | Tone mapping, contours, vieille photo, écran cathodique, pixel art : à quoi ils ressemblent, comment ils marchent, et comment écrire le tien |
| [10. Outils de débogage](10-debogage.md) | `GuiPass`, les canaux entre le jeu et ses panneaux, les mesures de temps, l'inspecteur de scène, suivre un chargement, couper une passe |
| [11. Erreurs et dépannage](11-erreurs.md) | `CoreError`, `ErrorReport`, et que faire quand rien ne s'affiche |
| [12. Audio](12-audio.md) | `Audio`, `Music`, `Sound` : jouer un morceau et le faire évoluer, jouer un bruitage |
| [13. Modèles 3D](13-modeles.md) | `ModelFile`, `Model` : lire un fichier glTF et en poser des exemplaires |
| [14. Galerie d'effets](14-galerie-effets.md) | 38 effets de plus, en images : bloom, brouillard, profondeur de champ, anticrénelage, pluie, crayon, cassette vidéo… |

Les numéros suivent l'ordre où les pages ont été écrites, pas toujours celui où les lire :

- **pour la logique d'un jeu** : 02 à 06, puis 13 pour les modèles et 12 pour le son ;
- **pour mettre au point** : 10 et 11 ;
- **pour changer ce qui s'affiche** : 09 et 14 s'il s'agit d'ajouter un effet, 07 et 08 pour écrire ses propres passes ;
- **pour modifier le moteur** : 01, avec le guide [Développer le moteur](../developper-le-moteur.md).

## Trouver un objet

| Je veux… | Objet | Page |
| --- | --- | --- |
| Ouvrir une fenêtre et lancer le jeu | `Application` | [03](03-demarrage.md#application) |
| Régler la fenêtre, la vsync… | `EngineConfig` | [03](03-demarrage.md#engineconfig) |
| Écrire un niveau, un menu, une pause | `GameState` | [04](04-boucle-et-etats.md#gamestate) |
| Changer d'état | `GameStateCommands` | [04](04-boucle-et-etats.md#changer-détat) |
| Lire le clavier et la souris | `InputView` | [04](04-boucle-et-etats.md#les-entrées) |
| Créer des objets et les faire bouger | `Scene`, `Transform` | [05](05-scene.md#scene) |
| Accrocher un objet à un autre | `ChildOf`, `WorldTransforms` | [05](05-scene.md#la-hiérarchie) |
| Cacher un objet | `Hidden` | [05](05-scene.md#montrer-et-cacher) |
| Éclairer la scène | `Light` | [05](05-scene.md#les-lumières) |
| Décrire un niveau dans un fichier | `SceneFile` | [05](05-scene.md#scenefile) |
| Charger un modèle fait dans Blender | `ModelFile`, `Model` | [13](13-modeles.md) |
| Animer un modèle | `AnimationPlayer` | [13](13-modeles.md#les-animations) |
| Placer une caméra | `Camera`, `Cameras` | [05](05-scene.md#les-caméras) |
| Me promener dans la scène | `FreeCameraController` | [05](05-scene.md#freecameracontroller) |
| Créer une forme | `Mesh`, `Shape` | [06](06-ressources.md#mesh) |
| Créer une texture | `Texture` | [06](06-ressources.md#texture) |
| Donner un aspect à une surface | `Material` | [06](06-ressources.md#material) |
| Donner du relief à une surface plate | `Texture::normal_map` | [06](06-ressources.md#les-normal-maps) |
| Mélanger métal et peinture sur une même surface | `surface_texture` | [06](06-ressources.md#la-texture-de-surface) |
| Voir à travers une surface | `Transparency` | [06](06-ressources.md#la-transparence) |
| Charger une ressource sans arrêter le jeu | `declare_file`, `declare`, `request` | [06](06-ressources.md#le-thread-de-chargement) |
| Choisir ce qui se charge en premier | `Priority` | [06](06-ressources.md#les-priorités) |
| Faire un écran de chargement | `Assets::progress` | [06](06-ressources.md#le-chargement) |
| Charger une pièce ou un niveau entier | `Scene::request`, `LoadingGroup` | [06](06-ressources.md#charger-une-pièce-ou-un-niveau) |
| Décider de ce qui est dessiné | `Renderer` | [07](07-rendu.md#renderer) |
| Envoyer des données au GPU à chaque frame | `FrameArena` | [07](07-rendu.md#framearena) |
| Dessiner tous les objets d'un coup | `GpuMeshes` | [07](07-rendu.md#gpumeshes) |
| Dessiner du verre dans le bon ordre | `SortedObjects` | [07](07-rendu.md#sortedobjects) |
| Lire un matériau et ses textures dans mon shader | `GpuMaterials`, `material.glsl` | [07](07-rendu.md#gpumaterials) |
| Calculer l'éclairage dans mon shader | `push_lighting`, `lighting.glsl` | [07](07-rendu.md#les-lumières) |
| Dessiner en plusieurs étapes | `RenderGraph`, `Pass` | [08](08-render-graph.md) |
| Afficher de fortes lumières | `FullScreenPass::tone_mapping` | [09](09-effets.md#tone-mapping) |
| Entourer les objets d'un trait | `FullScreenPass::outline` | [09](09-effets.md#contours) |
| Vieillir l'image | `FullScreenPass::old_photo` | [09](09-effets.md#vieille-photo) |
| Imiter un écran cathodique | `FullScreenPass::crt` | [09](09-effets.md#écran-cathodique) |
| Dessiner en gros pixels | `FullScreenPass::pixel_art` | [09](09-effets.md#pixel-art) |
| Faire briller les lampes et les néons | `FullScreenPass::add_bloom` | [14](14-galerie-effets.md#bloom) |
| Adoucir les bords en escalier | `FullScreenPass::fxaa` | [14](14-galerie-effets.md#anticrénelage) |
| Mettre du brouillard | `FullScreenPass::fog` | [14](14-galerie-effets.md#brouillard) |
| Flouter le fond, ou toute l'image | `depth_of_field`, `add_blur` | [14](14-galerie-effets.md#profondeur-de-champ) |
| Voir tous les effets | L'exemple `1029_effects` | [14](14-galerie-effets.md) |
| Écrire mon propre effet | `FullScreenPass::new` | [09](09-effets.md#écrire-ton-effet) |
| Afficher des panneaux de réglage | `GuiPass` | [10](10-debogage.md#guipass) |
| Changer le jeu depuis un panneau | `command_channel` | [10](10-debogage.md#changer-le-jeu-depuis-un-panneau) |
| Afficher un score dans un panneau | `value_channel` | [10](10-debogage.md#montrer-une-valeur-du-jeu) |
| Voir et modifier les entités pendant le jeu | `SceneInspector` | [10](10-debogage.md#linspecteur-de-scène) |
| Voir où en est chaque ressource | `loading_window` | [10](10-debogage.md#suivre-un-chargement) |
| Voir ce qu'apporte chaque passe | `passes_window` | [10](10-debogage.md#couper-des-passes) |
| Savoir ce qui ralentit le jeu | `StatsPanel`, `StatsOverlay`, `StatService` | [10](10-debogage.md#les-mesures-de-temps) |
| Jouer une musique | `Audio` | [12](12-audio.md#jouer-un-morceau) |
| Jouer un bruitage | `Audio`, `Sound` | [12](12-audio.md#jouer-un-bruitage) |
| Faire évoluer la musique, ou en changer | `Music` | [12](12-audio.md#changer-de-morceau) |
| Comprendre une erreur | `CoreError` | [11](11-erreurs.md) |

## Les autres documentations

- **La référence de chaque méthode** est dans le code, sous forme de commentaires. `cargo doc -p oxydoras-core --no-deps --open` l'ouvre dans le navigateur.
- **Les [tests](../../oxydoras-core/tests/README.md)** montrent chaque fonctionnalité en action, résultat vérifié à l'appui.
- **Les [exemples](../../oxydoras-example/README.md)** sont de petits programmes complets, avec une fenêtre. Ceux de core vont de `1002` à `1033`.
- **La [documentation d'`oxydoras-ext-vulkan`](../oxydoras-ext-vulkan/README.md)** explique les objets Vulkan dont se sert un `Renderer`.
- **La [documentation d'`oxydoras-ext-strudel`](../oxydoras-ext-strudel/README.md)** apprend à écrire une musique ou un bruitage.
- **La [feuille de route](../feuille-de-route/programme.md)** dit ce qui vient ensuite.

## Les exemples de code

`cargo test -p oxydoras-core --doc` compile tous les blocs de code Rust de ces pages. Si une modification du crate rend un exemple faux, les tests échouent.

Chaque exemple est complet, `use` compris. Pour ajouter une page, déclare-la aussi dans [`src/documentation.rs`](../../oxydoras-core/src/documentation.rs), sinon ses exemples ne sont pas vérifiés.
