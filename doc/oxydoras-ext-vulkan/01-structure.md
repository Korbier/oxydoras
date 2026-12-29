# 01. Structure du projet

[Sommaire](README.md) · Suivant : [À savoir](02-a-savoir.md)

## Les crates du dépôt

```mermaid
flowchart TD
    example["oxydoras-example<br/>programmes d'exemple"] --> core
    example --> vulkan
    core["oxydoras-core<br/>le moteur"] --> vulkan
    vulkan["oxydoras-ext-vulkan<br/>accès à Vulkan"] --> vma["oxydoras-ext-vma<br/>mémoire du GPU"]
    vulkan --> loader["Vulkan installé sur le PC"]
```

`oxydoras-ext-vulkan` ne connaît ni fenêtre, ni scène, ni matériau. Il reçoit une surface et des données, et les donne au GPU. `oxydoras-ext-strudel`, qui calcule le son, n'est pas sur ce schéma : les deux crates ne se connaissent pas.

## Les trois couches

Chaque couche s'appuie sur celle du dessous. Le même objet y existe donc sous trois formes, avec trois noms :

| Couche | Nom | Rôle | Qui s'en sert |
| --- | --- | --- | --- |
| `toolkit` | `Buffer` | Des objets prêts à l'emploi, qui font les choix courants. Un objet peut en réunir plusieurs, comme un buffer et sa mémoire | **Tout le monde** |
| `wrappers` | `RawBuffer` | Un type par objet Vulkan. Il le détruit tout seul et garde ses parents en vie, mais laisse tous les réglages à l'appelant | toolkit et les tests |
| `binding` | `VkBufferCreateInfo` | Les fonctions, structures et constantes de Vulkan, telles quelles. Les fonctions sont `unsafe` | Les wrappers et toolkit |

Pour créer un buffer, par exemple :

```mermaid
flowchart LR
    a["Buffer::new<br/>toolkit"] --> b["RawBuffer::with_allocator<br/>wrappers"]
    b --> c["vmaCreateBuffer<br/>oxydoras-ext-vma"]
    c --> d["vkCreateBuffer,<br/>vkBindBufferMemory<br/>pilote"]
```

**Règle pour choisir où ajouter du code.** Un wrapper gère un seul objet Vulkan, et n'expose que ce que Vulkan sait faire avec. Dès qu'il faut faire un choix ou posséder plusieurs objets, c'est le rôle de toolkit.

## Ce que voient les autres crates

Un autre crate n'a besoin que de deux modules :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::vk::{VkExtent2D, VkFormat}; // les types de Vulkan
use oxydoras_ext_vulkan::toolkit::buffer::Buffer; // les objets
```

- `toolkit::vk` rassemble à plat les types du binding utiles dans les descriptions : formats, usages, tailles. Inutile de connaître leur module d'origine.
- `wrappers` est **privé** hors du crate. La feature `low-level` le rend public, et seuls les tests du crate l'activent.
- Chaque objet de toolkit donne son wrapper par `raw()`. L'appeler depuis un autre crate est le signe qu'il manque quelque chose à toolkit.

## Les répertoires

```text
oxydoras-ext-vulkan/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── documentation.rs       fait compiler les exemples de ces pages par cargo test
│   ├── errors/vk_error.rs     VkError, la seule erreur du crate
│   ├── toolkit/               un répertoire par domaine
│   │   ├── vk.rs              les types de Vulkan, à plat
│   │   ├── memory.rs          MemoryAccess, MemoryBudget
│   │   ├── context/           Context, Instance, Surface, PhysicalDevice, DeviceSelector, Device, Queue
│   │   ├── buffer/            Buffer
│   │   ├── image/             Image, ImageResource, Sampler
│   │   ├── command/           CommandPool, CommandBuffer, BufferImageRegion
│   │   ├── sync/              Fence, Semaphore
│   │   ├── timestamp_pool.rs  TimestampPool
│   │   ├── pipeline/          Pipeline, PipelineLayout, ShaderModule
│   │   ├── descriptor_set/    DescriptorSetLayout, DescriptorPool, DescriptorSet
│   │   └── swap_chain/        SwapChain, SwapChainImage, SwapChainSelector
│   ├── wrappers/              les mêmes domaines, avec des types Raw…
│   └── binding/
│       ├── vk_library.rs      charge vulkan-1.dll ou libvulkan.so.1
│       ├── vk_vulkan.rs       VkVulkan : toutes les fonctions
│       ├── vk_chain.rs        push_next, le chaînage des structures
│       ├── constants/         versions, limites, noms de layers et d'extensions
│       ├── vk_vulkan_1_0/     une structure par fichier, puis les fonctions dans vk_vulkan.rs
│       ├── vk_vulkan_1_1/ … vk_vulkan_1_4/
│       └── vk_extension/      surface, swapchain, messages de debug
└── tests/                     numérotés du plus simple au plus évolué
```

À la racine de `toolkit`, il n'y a que `mod.rs` et des fichiers qui donnent un autre nom à des types (`vk.rs`, `memory.rs`). Tout le reste va dans le répertoire de son domaine.

## Les dépendances

| Crate | Pourquoi |
| --- | --- |
| `oxydoras-ext-vma` | Répartir la mémoire du GPU, avec Vulkan Memory Allocator |
| `libloading` | Charger la bibliothèque Vulkan pendant l'exécution : rien à lier à la compilation |
| `bitflags` | Les options combinables, comme `VkBufferUsageFlags` |
| `tracing` | Transmettre les messages des validation layers |

## Ajouter une fonctionnalité

1. **Binding** : ajoute les fonctions et structures qui manquent. La page [Le binding](11-binding.md) détaille les étapes.
2. **Wrapper**, s'il y a un nouvel objet Vulkan : suis le modèle de la page [Les wrappers](10-wrappers.md#le-modèle).
3. **Toolkit** : un type qui prend `&Device`, jamais un wrapper. Ajoute à `toolkit::vk` les types de Vulkan que sa description demande.
4. **Un test**, dans `oxydoras-ext-vulkan/tests`, avec le numéro suivant.
5. **Un exemple** dans `oxydoras-example`, si la fonctionnalité se voit.
6. **Cette documentation** : une section avec un exemple, et une ligne dans [Trouver un objet](README.md#trouver-un-objet).

Le code est en anglais, les commentaires et la documentation en français.
