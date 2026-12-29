# Glossaire

[Documentation](README.md)

Les mots qui reviennent dans la documentation, en une ou deux phrases. Le lien mène à la page qui explique.

## Le jeu

| Mot | Sens |
| --- | --- |
| **Composant** | Une donnée posée sur une entité, comme sa place (`Transform`) ou son aspect (`Appearance`). [Scène](oxydoras-core/05-scene.md#scene) |
| **ECS** | *Entity Component System* : ranger un jeu en entités, composants et systèmes. Le moteur se sert de `bevy_ecs` |
| **Entité** | Un objet du jeu. Ce n'est qu'un numéro : ses composants disent ce qu'il est |
| **État** | Une situation du jeu avec ses propres règles : menu, partie, pause. Les états forment une pile. [États](oxydoras-core/04-boucle-et-etats.md#gamestate) |
| **Frame** | Une image du jeu, et tout le travail pour la produire |
| **Interpolation** | Afficher un objet entre ses deux dernières places, pour un mouvement fluide même quand l'écran et la simulation ne vont pas au même rythme |
| **Pas de simulation** | L'avance du jeu, toujours de la même durée : 1/60 de seconde. Une frame en contient zéro, un ou plusieurs. [Le pas fixe](oxydoras-core/04-boucle-et-etats.md#le-pas-fixe) |
| **Ressource** | Dans la documentation, un mesh, une texture ou un matériau. [Ressources](oxydoras-core/06-ressources.md). Dans `bevy_ecs`, une `Resource` est une donnée unique du monde, comme un score |
| **Scène** | `Scene` : les entités du jeu et les systèmes qui les font avancer |
| **Système** | Une fonction appelée à chaque pas, qui demande les composants dont elle a besoin |

## Les objets et leur aspect

| Mot | Sens |
| --- | --- |
| **glTF** | Le format de fichier des modèles 3D, en `.gltf` ou `.glb`. Blender sait l'exporter. [Modèles](oxydoras-core/13-modeles.md) |
| **Handle** | Un numéro qui désigne une ressource sans la contenir. Il se copie sans rien coûter. [Les handles](oxydoras-core/02-a-savoir.md#les-handles) |
| **Matériau** | L'aspect d'une surface : couleur, métal, rugosité, textures. [Material](oxydoras-core/06-ressources.md#material) |
| **Mesh** | Une forme, faite de triangles |
| **Mipmaps** | Des copies de plus en plus petites d'une texture. Le GPU prend la bonne selon la distance, et l'image scintille moins |
| **Normale** | La direction vers laquelle une surface est tournée. La lumière en dépend |
| **Normal map** | Une texture qui penche les normales, pour donner du relief à une surface plate. [Les normal maps](oxydoras-core/06-ressources.md#les-normal-maps) |
| **Skinning** | Déformer un mesh d'après les os d'un squelette. [La peau des personnages](oxydoras-core/07-rendu.md#la-peau-des-personnages) |
| **Vertex** | Un sommet de triangle : sa place, sa normale, sa position dans la texture |

## Le rendu

| Mot | Sens |
| --- | --- |
| **HDR** | Une image où la lumière peut dépasser 1, donc distinguer une lampe du soleil. [Pourquoi le HDR](oxydoras-core/09-effets.md#pourquoi-le-hdr) |
| **Passe** | Une étape du dessin : la scène, un effet, l'interface. [Render graph](oxydoras-core/08-render-graph.md) |
| **Profondeur** | La distance de chaque pixel à la caméra, gardée dans une image à part. Ce qui est près cache ainsi ce qui est loin |
| **Render graph** | L'enchaînement des passes, et des images que l'une écrit et l'autre lit |
| **Renderer** | L'objet, fourni par le jeu, qui décide de ce qui est dessiné. [Renderer](oxydoras-core/07-rendu.md#renderer) |
| **SceneView** | La photo de la scène que le jeu donne au `Renderer` à chaque frame. Leur seul lien, avec les files d'`Assets` |
| **Shader** | Un petit programme qui tourne sur le GPU. Le *vertex shader* place les sommets, le *fragment shader* choisit la couleur des pixels. Écrit en GLSL, il est compilé en SPIR-V, un fichier `.spv` |
| **sRGB et linéaire** | Deux façons d'écrire une couleur : comme l'écran l'attend, ou en quantité de lumière. [Linéaire ou sRGB](oxydoras-core/02-a-savoir.md#linéaire-ou-srgb) |
| **Tone mapping** | Ramener une image HDR à ce que l'écran sait afficher. [Tone mapping](oxydoras-core/09-effets.md#tone-mapping) |

## Vulkan et le GPU

| Mot | Sens |
| --- | --- |
| **Barrière** | Un ordre au GPU : finir une écriture avant de commencer une lecture. [Barrières](oxydoras-ext-vulkan/05-commandes.md#buffer_barrier) |
| **Binding** | Deux sens. Dans ce projet, la traduction en Rust des fonctions de Vulkan. Dans un shader, le numéro d'une ressource |
| **Bindless** | Mettre toutes les textures dans un seul tableau, où chaque matériau cite la sienne par un numéro. [Bindless](oxydoras-ext-vulkan/07-descriptor-sets.md#bindless) |
| **Buffer** | Un morceau de mémoire que le GPU sait lire |
| **Command buffer** | La liste des commandes d'une frame, préparée par le CPU puis envoyée au GPU |
| **Descriptor set** | Ce qui relie un shader à ses buffers et à ses textures. [Descriptor sets](oxydoras-ext-vulkan/07-descriptor-sets.md) |
| **Dessin indirect** | Dessiner tous les objets avec une seule commande, dont le GPU lit les détails dans un buffer |
| **Fence, sémaphore** | Deux signaux du GPU. Le CPU attend une fence ; le GPU attend un sémaphore. [Synchronisation](oxydoras-ext-vulkan/05-commandes.md#fence) |
| **Frames en vol** | Les frames préparées par le CPU et pas encore finies par le GPU. [Plusieurs frames à la fois](oxydoras-core/02-a-savoir.md#plusieurs-frames-à-la-fois) |
| **lavapipe** | Un pilote Vulkan qui dessine avec le CPU. Il permet de lancer les tests sans carte graphique |
| **Pipeline** | Les shaders et tous les réglages d'un dessin, préparés à l'avance. [Pipeline](oxydoras-ext-vulkan/06-shaders-et-pipelines.md#pipeline) |
| **Staging** | La mémoire de passage entre le CPU et celle du GPU. [Staging](oxydoras-core/07-rendu.md#staging) |
| **Swapchain** | Les images de la fenêtre : l'une s'affiche pendant que le GPU dessine dans une autre. [SwapChain](oxydoras-ext-vulkan/08-fenetre-et-frames.md#swapchain) |
| **Toolkit** | La couche d'`oxydoras-ext-vulkan` à utiliser : des objets prêts à l'emploi. [Les trois couches](oxydoras-ext-vulkan/01-structure.md#les-trois-couches) |
| **Validation layers** | Un outil du SDK Vulkan, qui signale dans la console les règles non respectées. [Les validation layers](oxydoras-ext-vulkan/09-erreurs.md#les-validation-layers) |
| **VMA** | *Vulkan Memory Allocator*, la bibliothèque d'AMD qui répartit la mémoire du GPU |
| **Vsync** | Attendre l'écran avant d'afficher une image, pour ne pas en calculer d'inutiles |

## Le son

| Mot | Sens |
| --- | --- |
| **Cycle** | L'unité de temps d'un morceau, comme une mesure. [Écrire un morceau](oxydoras-ext-strudel/01-ecrire-un-morceau.md) |
| **Motif** | Ce qui se joue pendant un cycle, écrit en quelques signes : `"bd*4, ~ sd ~ sd"` |
| **Piste** | Une partie du morceau, comme la batterie ou la basse, que le jeu peut couper ou ajouter |
| **Strudel** | Un langage pour programmer de la musique, dont le moteur lit une partie |
