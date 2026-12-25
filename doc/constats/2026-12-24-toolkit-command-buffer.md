# Constat : command buffer de toolkit et suivi du layout

| Date du constat | Commit relu | Répertoires vérifiés |
| --- | --- | --- |
| 2026-12-24 | [`35e7b5f`](https://github.com/Korbier/oxydoras/commit/35e7b5f) | `oxydoras-vulkan/src/toolkit/command/`, `oxydoras-vulkan/src/toolkit/image.rs` |

Les chemins partent de `oxydoras-vulkan/src/toolkit/`. Les numéros de ligne correspondent au commit relu.

## Sommaire

- [En bref](#en-bref)
- [Ce qui est solide](#ce-qui-est-solide)
- [B1. `main` ne compile plus](#b1-main-ne-compile-plus)
- [B2. Le module `command` n'est pas branché, et parle à l'ancien moteur](#b2-le-module-command-nest-pas-branché-et-parle-à-lancien-moteur)
- [I1. Des barrières laissent passer des accès](#i1-des-barrières-laissent-passer-des-accès)
- [I2. L'image du swapchain peut changer de layout trop tôt](#i2-limage-du-swapchain-peut-changer-de-layout-trop-tôt)
- [I3. Le layout suivi peut mentir](#i3-le-layout-suivi-peut-mentir)
- [I4. Les copies ne vérifient rien, et limitent le streaming](#i4-les-copies-ne-vérifient-rien-et-limitent-le-streaming)
- [M1. Des handles bruts dans des fonctions sûres](#m1-des-handles-bruts-dans-des-fonctions-sûres)
- [M2. `submit_to_queue` ne suffit pas pour présenter](#m2-submit_to_queue-ne-suffit-pas-pour-présenter)
- [M3. Le dessin indirect dépend d'options jamais activées](#m3-le-dessin-indirect-dépend-doptions-jamais-activées)
- [M4. Finitions](#m4-finitions)
- [Ce qui a été vérifié, et ce qui ne l'a pas été](#ce-qui-a-été-vérifié-et-ce-qui-ne-la-pas-été)

## En bref

2 bloquants, 4 importants, 4 mineurs. Les deux bloquants viennent du portage depuis l'ancien moteur. Les importants étaient sans doute déjà là, et concernent surtout la synchronisation : sur un GPU, ces fautes donnent des images abîmées de temps en temps, sans message d'erreur.

Ordre conseillé : B1 tout de suite, puis B2, puis I1 à I3 ensemble, car ils touchent la même fonction. I4 avant le streaming, M2 en écrivant `submit` et `present`.

## Ce qui est solide

- **Le découpage.** Un helper par commande, regroupés par sujet : le code qui dessine sera bien plus lisible que `tests/017_wrappers_triangle.rs`.
- **`transition_image_layout(image, to)`.** L'appelant dit où il va, l'image sait d'où elle vient. C'est la bonne interface.
- **Le cas non prévu** a une barrière complète et un avertissement, plutôt qu'un oubli silencieux.
- **`Cell` pour le layout.** Il suffit ici : une image n'est déjà pas partageable entre threads.

## Bloquants

### B1. `main` ne compile plus

**Bloquant.** `image.rs:19`. Reproduit : 6 erreurs.

- **Ce qui casse.** `Cell` et `VkImageLayout` ne sont pas importés. Rien ne se construit, ni les tests, ni l'exemple.
- **Correction proposée.** Deux imports. Avec eux, tous les tests existants passent.

```rust
use std::cell::Cell;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkImageViewType};
```

### B2. Le module `command` n'est pas branché, et parle à l'ancien moteur

**Bloquant.** `mod.rs`, `command/`. Reproduit.

- **Ce qui casse.** `toolkit/mod.rs` ne déclare pas `command` : le compilateur ignore ces fichiers, donc aucune de leurs erreurs n'apparaît. Une fois déclaré, il reste à adapter :

| Dans le fichier | Aujourd'hui |
| --- | --- |
| `crate::engine::…`, `VulkanContext` | n'existent pas ici : `Arc<RawDevice>`, ou `&Device` à la création |
| `ManagedCommandBuffer`, `CommandBuffer { command_buffer: CommandBuffer }` | `CommandBuffer { raw_command_buffer: RawCommandBuffer }`, de même pour le pool |
| `ManagedPipeline`, `ImageResourceTrait` | `RawPipeline`, `Image` (voir I3 pour le swapchain) |
| `vulkan().vk_vulkan_1_0.vk_…` | `vulkan().v1_0().vk_…`, dans un `unsafe` avec son `// SAFETY:` |
| `VkRenderingInfo { p_color_attachments: … }`, `VkSubmitInfo { … }`, `VkBufferMemoryBarrier { …, ..Default::default() }` | champs privés : setters `color_attachments(…)`, `command_buffers(…)`, `buffer(…)` |
| `vk_cmd_set_viewport(…, 0, 1, …)`, `vk_cmd_bind_vertex_buffer` | le nombre vient de la slice, et la fonction s'appelle `vk_cmd_bind_vertex_buffers` |
| `image.layers`, `.extent`, `.format` | accesseurs : `layers()`, `extent()`, `format()` |
| `CommandPool::destroy` | à supprimer : `RawCommandPool` a un `Drop`, et chaque command buffer garde son pool en vie |

- **À décider au passage.** `CommandPoolDescription` recopie `RawCommandPoolDescription`, qui n'a qu'un champ. `CommandPool::new(&device, queue_family_index)` suffirait.
- **Test à ajouter.** `022_toolkit_commandes.rs` : le triangle de `017`, avec ces helpers à la place du binding.

## Importants

### I1. Des barrières laissent passer des accès

**Important.** `command/command_buffer.rs:261` à `:328`.

- **La règle.** Une barrière ne protège que les étapes et les accès qu'elle cite. Un accès oublié peut lire ou écrire avant que les données soient en place.
- **Ce qui casse.**

| Cas | Ce qui manque | Preuve |
| --- | --- | --- |
| Même layout, par exemple la profondeur d'une frame à l'autre | Le `return` de la ligne 261 passe avant la branche `DEPTH → DEPTH` prévue ligne 286, qui ne s'exécute donc jamais. Deux passes de couleur de suite ont le même problème. | Lecture. La validation ne signale pas ce cas. |
| Vers `COLOR_ATTACHMENT` | `COLOR_ATTACHMENT_READ`, utilisé par `LOAD_OP_LOAD` et par la transparence | Reproduit : `SYNC-HAZARD-READ-AFTER-WRITE` |
| `DEPTH_READ_ONLY → DEPTH_ATTACHMENT` | L'écriture. `STORE_OP_STORE`, choisi par `VkRenderingAttachmentInfo::depth`, écrit même en lecture seule | Reproduit : `SYNC-HAZARD-WRITE-AFTER-WRITE` |
| Profondeur, partout | `EARLY` et `LATE_FRAGMENT_TESTS` ensemble, en source comme en destination : les tests peuvent se faire dans l'une ou l'autre étape | Lecture |
| Vers `SHADER_READ_ONLY` | Le vertex shader, si une texture y est lue | Lecture |

- **Correction proposée.** Décrire chaque layout une fois, au lieu de chaque paire. La barrière se déduit des deux layouts : toutes les combinaisons sont couvertes, `TRANSFER_SRC` compris, avec moins de code.

```rust
/// Les étapes et les accès qui se servent d'une image dans cette disposition.
fn layout_usage(layout: VkImageLayout) -> (VkPipelineStageFlags, VkAccessFlags) {
    type L = VkImageLayout;
    type S = VkPipelineStageFlags;
    type A = VkAccessFlags;
    let shaders = S::VK_PIPELINE_STAGE_VERTEX_SHADER_BIT | S::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT;
    let depth_tests = S::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | S::VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT;
    let depth_access = A::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | A::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;

    match layout {
        L::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL => (S::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, A::VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | A::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT),
        L::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL => (depth_tests, depth_access),
        // L'écriture aussi : `STORE_OP_STORE` en fait une, même en lecture seule.
        L::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL => (depth_tests | shaders, depth_access | A::VK_ACCESS_SHADER_READ_BIT),
        L::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL => (shaders, A::VK_ACCESS_SHADER_READ_BIT),
        L::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL => (S::VK_PIPELINE_STAGE_TRANSFER_BIT, A::VK_ACCESS_TRANSFER_READ_BIT),
        L::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL => (S::VK_PIPELINE_STAGE_TRANSFER_BIT, A::VK_ACCESS_TRANSFER_WRITE_BIT),
        L::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR => (S::VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, A::empty()),
        _ => (S::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, A::VK_ACCESS_MEMORY_READ_BIT | A::VK_ACCESS_MEMORY_WRITE_BIT),
    }
}
```

- **Le `return`.** Le garder seulement pour `SHADER_READ_ONLY` et `TRANSFER_SRC` : deux lectures de suite n'ont pas besoin de barrière.
- **Essayé** sur lavapipe, avec la validation de synchronisation : plus aucun message, pour la couleur comme pour la profondeur.

### I2. L'image du swapchain peut changer de layout trop tôt

**Important.** `command/command_buffer.rs:293` et `:310`. Déduit de la documentation Khronos.

- **La règle.** `vkAcquireNextImageKHR` donne l'indice d'une image peut-être encore affichée. C'est le sémaphore qui dit quand elle est libre, et `submit` ne bloque que les étapes qu'on lui indique, en général `COLOR_ATTACHMENT_OUTPUT`.
- **Ce qui casse.** La barrière part de `TOP_OF_PIPE`, une étape que le sémaphore ne bloque pas. Le changement de layout, qui est une écriture, peut donc avoir lieu pendant que l'écran lit encore l'image.
- **Correction proposée.** Partir de l'étape de destination quand l'ancien layout est `UNDEFINED` ou `PRESENT_SRC`. La barrière s'enchaîne alors avec l'attente du sémaphore. C'est ce que fait [l'exemple de Khronos](https://github.com/KhronosGroup/Vulkan-Docs/wiki/Synchronization-Examples#swapchain-image-acquire-and-present).

```rust
let (dst_stage, dst_access) = layout_usage(to);
let (src_stage, src_access) = match from {
    VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED | VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR => (dst_stage, VkAccessFlags::empty()),
    _ => layout_usage(from),
};
```

### I3. Le layout suivi peut mentir

**Important.** `image.rs:76`, `command/command_buffer.rs:87`.

- **La règle.** Le layout change quand le GPU exécute la barrière. `current_layout` change dès qu'on l'enregistre.
- **Ce qui casse.** Les deux ne concordent que si les commandes sont envoyées une seule fois, dans l'ordre où elles sont enregistrées. Reproduit : une transition enregistrée, puis `reset` sans envoi. L'image se croit en `COLOR_ATTACHMENT`, le GPU la voit toujours en `UNDEFINED`, et la validation le signale à l'envoi. De plus, `set_current_layout` est public : n'importe qui peut écrire une valeur fausse.
- **Correction proposée.** Avec une seule queue et un enregistrement par frame, ce modèle simple convient. Le garder, écrire cette limite dans la documentation, et passer `set_current_layout` en `pub(crate)`.
- **Le swapchain.** Ses images sont des `RawSwapChainImage`, sans suivi. `ImageResourceTrait` servait sans doute à cela. Proposition : un type `SwapChainImage` dans toolkit, avec son layout, et un petit trait commun avec `Image`.
- **À savoir.** Il y a un seul layout pour toute l'image. Générer des mipmaps sur le GPU demandera un suivi par niveau.

### I4. Les copies ne vérifient rien, et limitent le streaming

**Important.** `command/command_buffer.rs:184` à `:252`.

- **La règle.** Le GPU lit et écrit où on le lui dit. `Buffer::write_at` vérifie déjà ses bornes, ces fonctions devraient en faire autant.
- **Ce qui casse.** Reproduit : copier un buffer de 16 octets dans une image de 64 × 64 est accepté sans erreur, et le GPU lirait 16 384 octets. Seule la validation le signale.
- **Ce qui manque pour le streaming.**
  - Les offsets valent toujours 0. Chaque chunk demande donc son propre buffer de transfert, et un gros vertex buffer ne peut pas être rempli en plusieurs fois.
  - `base_array_layer` vaut toujours 0 dans la version par région : les faces 1 à 5 d'une cubemap sont hors d'atteinte.
  - L'aspect est toujours `COLOR`.
- **Correction proposée.** Des offsets en paramètres, avec une petite struct de région. Renvoyer un `Result` après avoir comparé les tailles, comme `write_at`. Vérifier aussi que `current_layout` vaut `TRANSFER_DST_OPTIMAL`, maintenant que l'image le sait.

## Mineurs

### M1. Des handles bruts dans des fonctions sûres

**Mineur.** `command/command_buffer.rs:101`, `:136`, `:140`, `:152`, `:156`.

- **Ce qui casse.** `bind_index_buffer(buffer: VkNonDispatchableHandle, …)` accepte n'importe quel handle, même celui d'une image, sans `unsafe`. Les wrappers sont là pour empêcher cette confusion.
- **Correction proposée.** Prendre `&Buffer`, `&RawPipelineLayout`, `&[&RawDescriptorSet]`. Pour `push_constants<T>`, demander `T: Copy`, comme `Buffer::write`.
- **Vertex buffers.** `binding_count` disparaît : la longueur de la slice suffit. Une slice de `(&Buffer, offset)` évite deux listes de longueurs différentes, qui feraient paniquer le binding.

### M2. `submit_to_queue` ne suffit pas pour présenter

**Mineur.** `command/command_buffer.rs:165`.

- **Ce qui manque.** Les sémaphores : attendre l'image du swapchain, puis signaler la fin du rendu. À prévoir avec `acquire` et `present`.
- **Correction proposée.** Le placer sur la queue, avec les command buffers, les sémaphores et `Option<&RawFence>` en paramètres. Un seul envoi peut alors en contenir plusieurs.

### M3. Le dessin indirect dépend d'options jamais activées

**Mineur.** `command/command_buffer.rs:152`. Déduit à la lecture.

- **La règle.** `draw_count` supérieur à 1 demande l'option `multiDrawIndirect` du GPU, et un `first_instance` non nul demande `drawIndirectFirstInstance`.
- **Ce qui casse.** `DeviceDescription` ne permet d'activer ni l'une ni l'autre.
- **Correction proposée.** Les ajouter comme `use_sampler_anisotropy`, ou retirer la fonction jusqu'à ce qu'elle serve.

### M4. Finitions

**Mineur.**

- `u32::MAX` pour les familles de queues, lignes 202 et 203 : la constante `VK_QUEUE_FAMILY_IGNORED` existe.
- `begin` et `begin_with_usage` : `ONE_TIME_SUBMIT` convient à un enregistrement par frame, et mérite d'être le choix par défaut.
- `CommandBuffer::new` ne peut pas échouer : pas besoin de `Result`.
- Commentaires moitié en anglais, moitié en français.
- `cargo fmt` à passer sur les fichiers ajoutés.

## Ce qui a été vérifié, et ce qui ne l'a pas été

- **Exécuté :** `cargo check` sur `main` (6 erreurs), puis tous les tests (en debug) et clippy avec les deux imports de B1 : tout passe.
- **Reproduit** sur lavapipe : B1, B2, deux cas de I1, le `reset` de I3, la copie trop grande de I4. Pour cela, `command_buffer.rs` a été adapté dans une copie d'essai, sans changer ses barrières. Pour `DEPTH_READ_ONLY → DEPTH_ATTACHMENT`, les mêmes étapes et accès ont été rejoués dans un test à part.
- **Déduit à la lecture ou de la documentation :** les autres cas de I1, I2, M1, M2, M3.
- **Pas testé :** un vrai GPU, un vrai swapchain, les copies par région, le dessin indirect.
- **CI :** en échec en quelques secondes sur ce commit, sans doute le quota GitHub. Elle échouerait de toute façon, à cause de B1.
