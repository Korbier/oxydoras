# Documentation d'oxydoras-ext-vulkan

`oxydoras-ext-vulkan` donne accès à Vulkan 1.3 depuis Rust. Cette documentation s'adresse à qui veut **s'en servir** : comment le crate est rangé, ce qu'il faut savoir avant de commencer, et un exemple pour chaque objet.

Pour faire un jeu, tu n'en as pas besoin : [`oxydoras-core`](../oxydoras-core/README.md) s'en charge. Ces pages servent à écrire ses propres passes de rendu, ou à modifier le moteur. Si tu n'as jamais fait de Vulkan, lis d'abord un des tutoriels des [liens utiles](12-liens.md), et garde le [glossaire](../glossaire.md#vulkan-et-le-gpu) à portée de main.

Tu veux voir quelque chose à l'écran tout de suite ? Sous Windows, lance l'exemple `2001_triangle_toolkit`, puis reviens lire le [démarrage](03-demarrage.md) :

```sh
cargo run -p oxydoras-example --example 2001_triangle_toolkit
```

## Sommaire

| Page | Ce qu'elle couvre |
| --- | --- |
| [01. Structure du projet](01-structure.md) | Les trois couches, les répertoires, où trouver et où ajouter quoi |
| [02. À savoir](02-a-savoir.md) | Les règles valables partout : durée de vie, attente du GPU, erreurs, threads, conventions, limites actuelles |
| [03. Démarrage](03-demarrage.md) | `VkVulkan`, `Context`, `Instance`, `Surface`, `PhysicalDevice`, `DeviceSelector`, `Device` |
| [04. Mémoire et ressources](04-memoire-et-ressources.md) | `Buffer`, `Image`, `ImageView`, `Sampler`, choix et suivi de la mémoire |
| [05. Commandes et synchronisation](05-commandes.md) | `CommandPool`, `CommandBuffer`, `Queue`, `Fence`, `Semaphore`, barrières, copies |
| [06. Shaders et pipelines](06-shaders-et-pipelines.md) | `ShaderModule`, `PipelineLayout`, `Pipeline`, push constants, dessin indirect |
| [07. Descriptor sets](07-descriptor-sets.md) | Donner des buffers et des textures aux shaders, bindless compris |
| [08. Fenêtre et frames](08-fenetre-et-frames.md) | `SwapChain`, boucle de rendu, changement de taille |
| [09. Erreurs et dépannage](09-erreurs.md) | `VkError`, validation layers, et que faire devant chaque message |
| [10. Les wrappers](10-wrappers.md) | La couche intermédiaire, pour qui modifie le crate |
| [11. Le binding](11-binding.md) | Les fonctions brutes de Vulkan, et comment en ajouter une |
| [12. Liens utiles](12-liens.md) | La documentation externe, classée par sujet |

Pour utiliser le crate, les pages 02 à 09 suffisent. Les pages 10 et 11 servent à le modifier.

## Trouver un objet

| Je veux… | Objet | Page |
| --- | --- | --- |
| Charger Vulkan | `VkLibrary`, `VkVulkan` | [03](03-demarrage.md#charger-vulkan) |
| Tout préparer pour une fenêtre | `Context` | [03](03-demarrage.md#context) |
| Me servir du GPU sans fenêtre | `Instance`, `DeviceSelector`, `Device` | [03](03-demarrage.md#sans-fenêtre) |
| Connaître les GPU et leurs limites | `PhysicalDevice` | [03](03-demarrage.md#physicaldevice) |
| Recevoir les messages de Vulkan | `DebuggerDescription` | [03](03-demarrage.md#debuggerdescription) |
| Relier Vulkan à une fenêtre | `Surface` | [03](03-demarrage.md#surface) |
| Stocker des sommets ou des paramètres | `Buffer` | [04](04-memoire-et-ressources.md#buffer) |
| Créer une texture ou une image où dessiner | `Image` | [04](04-memoire-et-ressources.md#image) |
| Montrer une partie d'une image | `ImageView` | [04](04-memoire-et-ressources.md#imageview) |
| Régler la lecture d'une texture | `Sampler` | [04](04-memoire-et-ressources.md#sampler) |
| Savoir combien de mémoire il reste | `MemoryBudget` | [04](04-memoire-et-ressources.md#memorybudget) |
| Enregistrer des commandes | `CommandPool`, `CommandBuffer` | [05](05-commandes.md#commandpool-et-commandbuffer) |
| Envoyer des commandes au GPU | `Queue`, `SubmitDescription` | [05](05-commandes.md#queue) |
| Attendre le GPU depuis le CPU | `Fence` | [05](05-commandes.md#fence) |
| Faire attendre un envoi par un autre | `Semaphore` | [05](05-commandes.md#semaphore) |
| Mesurer le temps du GPU | `TimestampPool` | [05](05-commandes.md#mesurer-le-temps-du-gpu) |
| Changer la disposition d'une image | `transition_image_layout`, `ImageResource` | [05](05-commandes.md#disposition-des-images) |
| Copier vers un buffer ou une image | `VkBufferCopy`, `BufferImageRegion` | [05](05-commandes.md#copies) |
| Charger un shader | `ShaderModule` | [06](06-shaders-et-pipelines.md#shadermodule) |
| Décrire ce que les shaders reçoivent | `PipelineLayout` | [06](06-shaders-et-pipelines.md#pipelinelayout) |
| Choisir la façon de dessiner | `Pipeline` | [06](06-shaders-et-pipelines.md#pipeline) |
| Donner des ressources à un shader | `DescriptorSetLayout`, `DescriptorPool`, `DescriptorSet` | [07](07-descriptor-sets.md) |
| Lier un type du moteur | `DescriptorSetLinkable` | [07](07-descriptor-sets.md#descriptorsetlinkable) |
| Afficher dans une fenêtre | `SwapChain`, `SwapChainImage` | [08](08-fenetre-et-frames.md) |
| Comprendre une erreur | `VkError` | [09](09-erreurs.md) |

## Les autres documentations

- **La référence de chaque méthode** est dans le code, sous forme de commentaires. `cargo doc -p oxydoras-ext-vulkan --no-deps --open` l'ouvre dans le navigateur.
- **Les [tests](../../oxydoras-ext-vulkan/tests/README.md)** montrent chaque fonctionnalité en action, résultat vérifié à l'appui.
- **Les [exemples](../../oxydoras-example/README.md)** sont de petits programmes complets, avec une fenêtre.
- **La [documentation d'`oxydoras-core`](../oxydoras-core/README.md)** présente le moteur bâti sur ce crate.
- **Le guide [Développer le moteur](../developper-le-moteur.md)** donne les règles du projet et les vérifications à lancer.
- **Le [programme](../feuille-de-route/programme.md)** dit ce qui vient ensuite.

## Les exemples de code

`cargo test -p oxydoras-ext-vulkan --doc` compile tous les blocs de code Rust de ces pages. Si une modification du crate rend un exemple faux, les tests échouent.

Chaque exemple est complet, `use` compris. La plupart sont des fonctions à copier dans ton programme. Ils donnent aux objets les réglages les plus courants : la référence liste les autres.

Pour ajouter une page, déclare-la aussi dans [`src/documentation.rs`](../../oxydoras-ext-vulkan/src/documentation.rs), sinon ses exemples ne sont pas vérifiés.
