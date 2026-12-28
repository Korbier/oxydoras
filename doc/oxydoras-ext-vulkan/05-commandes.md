# 05. Commandes et synchronisation

[Sommaire](README.md) · Précédent : [Mémoire et ressources](04-memoire-et-ressources.md) · Suivant : [Shaders et pipelines](06-shaders-et-pipelines.md)

Rien ne se fait sur le GPU sans passer par ici : on enregistre des commandes, on les envoie, puis on attend si besoin. Lis d'abord [le CPU et le GPU ne travaillent pas en même temps](02-a-savoir.md#le-cpu-et-le-gpu-ne-travaillent-pas-en-même-temps).

## CommandPool et CommandBuffer

Un `CommandPool` fournit des `CommandBuffer`. Un `CommandBuffer` enregistre des commandes, une méthode par commande, entre `begin` et `end`.

L'exemple le plus simple envoie quelques commandes et attend la fin. C'est ce qu'il faut pour un chargement au démarrage :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_ext_vulkan::toolkit::sync::fence::{Fence, FenceDescription};
use oxydoras_ext_vulkan::toolkit::vk::VkCommandBufferLevel;

fn submit_and_wait<T>(device: &Device, record: impl FnOnce(&CommandBuffer) -> Result<T, VkError>) -> Result<T, VkError> {
    let queue = device.graphic_queue();
    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(queue.queue_family_index()))?;
    let commands = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;

    commands.begin()?;
    let result = record(&commands)?;
    commands.end()?;

    let finished = Fence::new(device, &FenceDescription::default())?;
    queue.submit(&SubmitDescription { command_buffers: &[&commands], ..Default::default() }, Some(&finished))?;
    finished.wait_for(u64::MAX)?;
    Ok(result)
}
```

Avec elle, les fonctions de la page précédente s'écrivent `submit_and_wait(device, |commands| upload_texture(device, commands, 256, 256, &pixels))`. Le buffer de transfert fait partie du résultat : il vit donc assez longtemps.

**Ne t'en sers pas à chaque frame** : le CPU y attend le GPU. Une boucle de rendu garde un command buffer par frame en vol et le réutilise, voir [Fenêtre et frames](08-fenetre-et-frames.md).

À retenir :

- `begin` efface l'enregistrement précédent. Le GPU doit l'avoir terminé.
- `begin` prépare un enregistrement à envoyer **une seule fois**. Pour l'envoyer plusieurs fois, utilise `begin_with_usage(VkCommandBufferUsageFlags::empty())`, sans y changer la disposition d'une image.
- Garde le command buffer jusqu'à ce que le GPU ait fini, comme tout ce qu'il cite.

| Commandes | Méthodes |
| --- | --- |
| Ouvrir et fermer un rendu | `begin_rendering`, `end_rendering` |
| Choisir comment dessiner | `bind_graphic_pipeline`, `bind_graphic_descriptor_sets`, `push_constants` |
| Choisir où dessiner | `set_viewport_and_scissor`, `set_viewport`, `set_scissor`, `set_scissor_rect` |
| Choisir les faces à dessiner | `set_cull_mode`, `set_front_face`, si le pipeline le [permet](06-shaders-et-pipelines.md#les-réglages) |
| Choisir quoi dessiner | `bind_vertex_buffers`, `bind_index_buffer` |
| Dessiner | `draw`, `draw_indexed`, `draw_indexed_indirect` |
| Copier | `transfer_buffer_to_buffer`, `transfer_buffer_to_image`, `transfer_buffer_to_image_region` |
| Mettre dans l'ordre | `buffer_barrier`, `transition_image_layout` |

### Enregistrer un dessin

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::image::Image;
use oxydoras_ext_vulkan::toolkit::pipeline::Pipeline;
use oxydoras_ext_vulkan::toolkit::vk::{VkExtent2D, VkImageLayout, VkIndexType, VkRenderingAttachmentInfo};

/// Un mesh sur fond noir, dans `color`, avec un test de profondeur.
fn record_mesh(commands: &CommandBuffer, color: &Image, depth: &Image, pipeline: &Pipeline, vertices: &Buffer, indices: &Buffer, index_count: u32) -> Result<(), VkError> {
    let size = VkExtent2D::new(color.extent().width(), color.extent().height());

    // Les deux images vont servir au dessin.
    commands.transition_image_layout(color, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
    commands.transition_image_layout(depth, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

    // `color` et `depth` effacent l'image au début, et gardent le résultat à la fin.
    let color_attachment = VkRenderingAttachmentInfo::color(color.image_view()?.handle(), [0.0, 0.0, 0.0, 1.0]);
    let depth_attachment = VkRenderingAttachmentInfo::depth(depth.image_view()?.handle());
    commands.begin_rendering(&size, Some(depth_attachment), &[color_attachment]);

    commands.bind_graphic_pipeline(pipeline);
    commands.set_viewport_and_scissor(&size);
    commands.bind_vertex_buffers(0, &[(vertices, 0)]);
    commands.bind_index_buffer(indices, 0, VkIndexType::VK_INDEX_TYPE_UINT32);
    commands.draw_indexed(index_count, 1, 0, 0, 0);

    commands.end_rendering();
    Ok(())
}
```

Pour ajouter à une image sans l'effacer, écris `.load_op(VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_LOAD)` sur l'attachment.

Les copies et les barrières sont interdites entre `begin_rendering` et `end_rendering`.

## Queue

Le chemin vers le GPU. Le device les fournit : tu n'en crées pas.

| Méthode | Effet |
| --- | --- |
| `submit(&description, fence)` | Envoie des command buffers, et rend la main aussitôt |
| `present(&swap_chain, index)` | Affiche une image dans la fenêtre. À appeler sur `device.present_queue()` |
| `wait_idle()` | Attend tout ce que la queue a reçu |

Des command buffers envoyés à une même queue **démarrent** dans l'ordre, mais se chevauchent ensuite. L'ordre d'envoi ne remplace donc pas les barrières.

Un command buffer va sur une queue de la même famille que son pool.

## Fence

Prévient le CPU que le GPU a fini un envoi. Le premier exemple de cette page en montre l'usage simple. On peut aussi demander sans attendre, par exemple pour libérer un buffer de transfert :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::sync::fence::Fence;

/// Un chargement en cours, et tout ce que le GPU utilise pour lui.
struct Upload {
    finished: Fence,
    commands: CommandBuffer,
    staging: Buffer,
}

/// Oublie les chargements terminés, sans jamais bloquer. À appeler une fois par frame.
fn forget_finished_uploads(uploads: &mut Vec<Upload>) -> Result<(), VkError> {
    let mut error = None;
    uploads.retain(|upload| match upload.finished.wait_for(0) {
        Ok(finished) => !finished,
        Err(cause) => {
            error = Some(cause);
            true
        }
    });
    error.map_or(Ok(()), Err)
}
```

- `wait_for(durée)` renvoie `false` si la durée, en nanosecondes, s'écoule avant.
- Avant de réutiliser une fence, appelle `reset()`.
- `FenceDescription { signaled: true }` la crée déjà signalée : la première attente ne bloque pas. C'est ce qu'il faut pour une boucle de frames.

## Semaphore

Fait attendre un envoi jusqu'à la fin d'un autre, entièrement sur le GPU.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_ext_vulkan::toolkit::sync::fence::Fence;
use oxydoras_ext_vulkan::toolkit::sync::semaphore::Semaphore;
use oxydoras_ext_vulkan::toolkit::vk::VkPipelineStageFlags;

/// `second` commence ses dessins quand `first` est terminé. Garder tous ces objets jusqu'à ce que `finished` soit signalée.
fn submit_in_order(device: &Device, first: &CommandBuffer, second: &CommandBuffer, between: &Semaphore, finished: &Fence) -> Result<(), VkError> {
    let queue = device.graphic_queue();
    queue.submit(&SubmitDescription { command_buffers: &[first], signal_semaphores: &[between], ..Default::default() }, None)?;

    let wait = [(between, VkPipelineStageFlags::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT)];
    queue.submit(&SubmitDescription { command_buffers: &[second], wait_semaphores: &wait, ..Default::default() }, Some(finished))
}
```

Entre deux envois à la même queue, une barrière suffit et coûte moins cher. Le sémaphore est surtout indispensable avec le [swapchain](08-fenetre-et-frames.md).

Chaque attente consomme un signal : un sémaphore signalé doit être attendu une fois avant d'être signalé à nouveau.

## buffer_barrier

Sans barrière, le GPU peut lire un buffer pendant qu'une commande précédente y écrit encore. Il en faut une dès que deux usages se suivent et que l'un des deux écrit.

`buffer_barrier(&buffer, avant, après)` se lit : « finis *avant*, puis laisse passer *après* ». Chacun est une étape du GPU et l'accès qu'elle fait :

| Usage du buffer | Étape (`VkPipelineStageFlags`) | Accès (`VkAccessFlags`) |
| --- | --- | --- |
| Écrit par une copie | `TRANSFER` | `TRANSFER_WRITE` |
| Source d'une copie | `TRANSFER` | `TRANSFER_READ` |
| Sommets | `VERTEX_INPUT` | `VERTEX_ATTRIBUTE_READ` |
| Indices | `VERTEX_INPUT` | `INDEX_READ` |
| Uniform buffer | `VERTEX_SHADER` ou `FRAGMENT_SHADER` | `UNIFORM_READ` |
| Storage buffer, en lecture | `VERTEX_SHADER` ou `FRAGMENT_SHADER` | `SHADER_READ` |
| Paramètres d'un dessin indirect | `DRAW_INDIRECT` | `INDIRECT_COMMAND_READ` |
| Lu par le CPU | `HOST` | `HOST_READ` |

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::vk::{VkAccessFlags, VkBufferCopy, VkPipelineStageFlags};

const COPY: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
const VERTEX_READ: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT);

/// Remplace des sommets que la frame précédente lit peut-être encore, sans faire attendre le CPU.
fn replace_vertices(commands: &CommandBuffer, staging: &Buffer, vertices: &Buffer) -> Result<(), VkError> {
    commands.buffer_barrier(vertices, VERTEX_READ, COPY); // les dessins précédents ont fini de lire
    commands.transfer_buffer_to_buffer(staging, vertices, &VkBufferCopy::full(vertices.size()))?;
    commands.buffer_barrier(vertices, COPY, VERTEX_READ); // les dessins suivants voient les nouveaux sommets
    Ok(())
}
```

Un buffer rempli par le CPU avant `submit` n'a pas besoin de barrière : l'envoi rend ses écritures visibles.

Les validation layers ne vérifient pas les barrières par défaut. Pour cela, active la [validation de la synchronisation](09-erreurs.md#vérifier-les-barrières).

## Disposition des images

Le GPU range une image différemment selon son usage : c'est sa *disposition* (layout). `transition_image_layout` la change et place la bonne barrière. **Tu donnes le prochain usage, toolkit connaît le précédent.**

| Avant de… | Disposition (`VK_IMAGE_LAYOUT_…`) |
| --- | --- |
| Dessiner des couleurs | `COLOR_ATTACHMENT_OPTIMAL` |
| Tester et écrire la profondeur | `DEPTH_STENCIL_ATTACHMENT_OPTIMAL` |
| Tester la profondeur sans l'écrire | `DEPTH_STENCIL_READ_ONLY_OPTIMAL` |
| Lire dans un shader | `SHADER_READ_ONLY_OPTIMAL` |
| Recevoir une copie | `TRANSFER_DST_OPTIMAL` |
| Être copiée | `TRANSFER_SRC_OPTIMAL` |
| Présenter à l'écran | `PRESENT_SRC_KHR` |

Appelle-la **même si la disposition ne change pas**, par exemple avant une seconde passe dans la même image. Elle sépare alors les deux écritures.

### ImageResource

Le trait des images dont toolkit suit la disposition : `Image` et `SwapChainImage`. Il permet d'écrire du code qui accepte les deux :

```rust
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::image::image_resource::ImageResource;
use oxydoras_ext_vulkan::toolkit::vk::VkImageLayout;

/// Prépare toutes les cibles d'une passe, qu'elles viennent du swapchain ou non.
fn prepare_targets(commands: &CommandBuffer, targets: &[&dyn ImageResource]) {
    for target in targets {
        commands.transition_image_layout(*target, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
    }
}
```

`current_layout()` donne la disposition après les commandes déjà **enregistrées**. Elle est donc juste si chaque command buffer est envoyé une fois, dans l'ordre d'enregistrement. Un command buffer enregistré puis abandonné rend le suivi faux.

Le suivi vaut pour toute l'image : impossible de donner une disposition différente à un seul niveau de mipmap.

## Copies

### D'un buffer à un autre

`VkBufferCopy` décrit la partie à copier. Plusieurs copies peuvent partager un seul buffer de transfert, et une seule barrière suffit après toutes si elles ne se chevauchent pas.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::vk::VkBufferCopy;

/// Ajoute un mesh dans un grand buffer partagé, à partir de `dst_offset`. Il reste à placer la barrière.
fn append_mesh(commands: &CommandBuffer, staging: &Buffer, shared: &Buffer, dst_offset: u64) -> Result<(), VkError> {
    commands.transfer_buffer_to_buffer(staging, shared, &VkBufferCopy { src_offset: 0, dst_offset, size: staging.size() })
}
```

### Une image, morceau par morceau

`transfer_buffer_to_image` remplit le premier niveau de mipmap, toutes couches comprises. `BufferImageRegion` désigne des lignes entières d'un niveau et d'une couche. De quoi étaler un envoi sur plusieurs frames, ou remplir les mipmaps :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::command::BufferImageRegion;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::image::Image;
use oxydoras_ext_vulkan::toolkit::image::image_resource::ImageResource;
use oxydoras_ext_vulkan::toolkit::vk::VkImageLayout;

/// `staging` contient tous les niveaux, du plus grand au plus petit, à 4 octets par pixel.
fn copy_all_mips(commands: &CommandBuffer, staging: &Buffer, image: &Image) -> Result<(), VkError> {
    commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);

    let (mut width, mut height) = (image.extent().width(), image.extent().height());
    let mut buffer_offset = 0;
    for mip_level in 0..image.mip_levels() {
        commands.transfer_buffer_to_image_region(staging, image, &BufferImageRegion { buffer_offset, row_count: height, mip_level, ..Default::default() })?;

        // Chaque niveau est deux fois plus petit, sans descendre sous un pixel.
        buffer_offset += u64::from(width) * u64::from(height) * 4;
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
    }

    commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
    Ok(())
}
```

Les copies vérifient tout avant d'appeler Vulkan : taille du buffer, lignes, niveau, couche, alignement. Une erreur dit ce qui déborde.

## Mesurer le temps du GPU

Le CPU ne peut pas chronométrer le GPU : `submit` rend la main avant que le travail commence. C'est donc le GPU qui note l'heure, dans un `TimestampPool`, chaque fois qu'il arrive à un `write_timestamp`.

```rust
use std::time::Duration;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::timestamp_pool::TimestampPool;

/// À chaque frame, une fois sa fence attendue. Le pool a été créé avec `TimestampPool::new(device, 2)`, un par frame en vol.
fn record_measured(commands: &CommandBuffer, pool: &TimestampPool, draw: impl FnOnce(&CommandBuffer)) -> Result<Option<Duration>, VkError> {
    // Ce que le GPU a noté la dernière fois. Rien à la première frame.
    let previous = pool.read()?.and_then(|times| times.last().copied());

    commands.reset_timestamps(pool);
    commands.write_timestamp(pool)?;
    draw(commands);
    commands.write_timestamp(pool)?;
    Ok(previous)
}
```

- Un timestamp attend la fin de toutes les commandes précédentes. Les mesures qui se suivent s'additionnent donc sans se recouvrir.
- `read` n'attend pas : `None` si le GPU n'a pas fini.
- Un vieux GPU peut ne pas savoir mesurer : `TimestampPool::is_supported` le dit.

## Pour aller plus loin

- Tests : [`022_toolkit_commands.rs`](../../oxydoras-ext-vulkan/tests/022_toolkit_commands.rs), [`023_layouts.rs`](../../oxydoras-ext-vulkan/tests/023_layouts.rs), [`024_copies.rs`](../../oxydoras-ext-vulkan/tests/024_copies.rs), [`025_queue.rs`](../../oxydoras-ext-vulkan/tests/025_queue.rs), [`030_buffer_rewrite.rs`](../../oxydoras-ext-vulkan/tests/030_buffer_rewrite.rs), [`032_timestamps.rs`](../../oxydoras-ext-vulkan/tests/032_timestamps.rs)
- [Exemples de synchronisation](https://docs.vulkan.org/guide/latest/synchronization_examples.html), le guide à garder sous la main. Il utilise les noms de `synchronization2`, en `VK_ACCESS_2_…` : les idées sont les mêmes
- Vulkan : [le chapitre sur la synchronisation](https://docs.vulkan.org/spec/latest/chapters/synchronization.html), [`VkImageLayout`](https://docs.vulkan.org/refpages/latest/refpages/source/VkImageLayout.html), [`vkQueueSubmit`](https://docs.vulkan.org/refpages/latest/refpages/source/vkQueueSubmit.html)
