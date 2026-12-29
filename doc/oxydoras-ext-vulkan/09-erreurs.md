# 09. Erreurs et dépannage

[Sommaire](README.md) · Précédent : [Fenêtre et frames](08-fenetre-et-frames.md) · Suivant : [Les wrappers](10-wrappers.md)

Un problème se montre de deux façons :

- une **erreur** `VkError`, renvoyée par la fonction : quelque chose a échoué, ou a été refusé avant d'appeler Vulkan ;
- un **message des validation layers** : Vulkan a accepté l'appel, mais une règle n'est pas respectée. Le programme semble parfois marcher.

## VkError

La seule erreur du crate. Elle s'affiche en français, et `source()` donne la cause d'origine quand il y en a une.

```rust
use std::error::Error;

/// Le message, puis ses causes : fichier introuvable, bibliothèque absente...
fn print_error(error: &dyn Error) {
    eprintln!("erreur : {error}");
    let mut cause = error.source();
    while let Some(error) = cause {
        eprintln!("  à cause de : {error}");
        cause = error.source();
    }
}
```

La plupart des erreurs arrêtent le programme. Quelques-unes appellent une réaction :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::vk::VkResult;

enum Reaction {
    /// Rien de grave : réessayer plus tard.
    Wait,
    /// Libérer des ressources, puis réessayer.
    FreeMemory,
    /// Le GPU ne répond plus : tout recréer, ou quitter.
    Restart,
    Quit,
}

fn react(error: &VkError) -> Reaction {
    match error {
        VkError::SwapChainZeroExtent => Reaction::Wait, // fenêtre réduite
        VkError::Vulkan(VkResult::VK_ERROR_OUT_OF_DEVICE_MEMORY) => Reaction::FreeMemory,
        VkError::Vulkan(VkResult::VK_ERROR_DEVICE_LOST) => Reaction::Restart,
        _ => Reaction::Quit,
    }
}
```

### Au démarrage

| Erreur | Cause | Que faire |
| --- | --- | --- |
| `Load(VkLoadError::Library)` | Vulkan n'est pas installé | Mettre à jour le pilote graphique |
| `Load(VkLoadError::Symbol)` ou `Command` | Vulkan est trop ancien | Mettre à jour le pilote : il faut Vulkan 1.3 |
| `Load(VkLoadError::Extension)` | Une extension utilisée n'est pas activée | L'ajouter à `extensions`, ou à `surface_extensions` |
| `Vulkan(VK_ERROR_LAYER_NOT_PRESENT)` | Les validation layers sont absentes | Installer le [SDK Vulkan](https://vulkan.lunarg.com/), ou mettre `debugger: None`. `Instance::has_validation_layers` permet de vérifier avant |
| `Vulkan(VK_ERROR_EXTENSION_NOT_PRESENT)` | Le pilote n'a pas une extension d'instance | Vérifier son nom |
| `DeviceNotFound` | Aucun GPU compatible | Vérifier le pilote |
| `PhysicalDeviceVersionTooOld` | Le GPU s'arrête avant Vulkan 1.3 | Aucun remède, sauf une mise à jour du pilote |
| `PhysicalDeviceExtensionNotSupported`, `PhysicalDeviceFeatureNotSupported` | Le GPU n'a pas ce que tu demandes | S'en passer : voir [`DeviceSelector`](03-demarrage.md#deviceselector) |
| `DeviceGraphicQueueNotSupported`, `DevicePresentQueueNotSupported` | Le GPU ne dessine pas, ou pas dans cette fenêtre | Essayer un autre GPU |
| `DeviceQueueFamilyNotRequested` | Une famille de queues absente de la description | Utiliser la description renvoyée par `DeviceSelector::select` |

### Ressources

| Erreur | Cause |
| --- | --- |
| `BufferNotMapped` | `write` ou `read` sans `map` |
| `AllocationReservedToGpu` | `map` sur une ressource `MemoryAccess::Gpu` |
| `BufferWriteOutOfBounds`, `BufferCopyOutOfBounds` | L'écriture ou la copie dépasse la fin du buffer |
| `ImageNoDefaultView` | L'image ne sert qu'à des copies. Ajouter un usage, comme `SAMPLED` |
| `ImageNotReadyForCopy` | Passer d'abord l'image en `TRANSFER_DST_OPTIMAL` |
| `ImageCopyOutOfBounds`, `ImageCopyMisaligned` | La région sort de l'image, ou coupe un pixel ou un bloc compressé. Le message précise |
| `ImageCopyFormatNotSupported` | Toolkit ne connaît pas la taille d'un pixel de ce format |

### Shaders, pipelines et descriptor sets

| Erreur | Cause |
| --- | --- |
| `ShaderModuleFileError` | Fichier introuvable ou illisible, ou de taille impossible. `source()` précise |
| `ShaderModuleInvalidSpirv` | Le fichier n'est pas du SPIR-V, souvent du GLSL non compilé |
| `PipelineBlendStatesMismatch` | Il faut un état de transparence par format de couleur |
| `DescriptorSetBindingNotFound` | Le layout n'a pas ce numéro |
| `DescriptorSetElementOutOfBounds` | Le tableau a moins d'éléments |
| `DescriptorSetTypeMismatch` | Une texture sur un binding de buffer, ou l'inverse |
| `DescriptorSetInvalidBufferRange` | La partie est vide, ou sort du buffer |
| `DescriptorPoolStillInUse` | Il reste un `DescriptorSet` de ce pool quand on appelle `reset` |
| `Vulkan`, affiché `VkResult(-1000069000)` | `VK_ERROR_OUT_OF_POOL_MEMORY`, que le binding ne nomme pas encore. Le pool est plein : l'agrandir, ou appeler `reset`. Certains pilotes, comme lavapipe, acceptent de dépasser et ne renvoient rien |

### Swapchain

| Erreur | Cause |
| --- | --- |
| `SwapChainZeroExtent` | La fenêtre est réduite. Attendre |
| `SwapChainAlreadyReplaced` | Le même `old_swap_chain` a déjà servi. Réessayer avec `None` |
| `SwapChainNoSuitableSurfaceFormat` | La fenêtre ne propose aucun des formats que toolkit accepte |

### Mesures de temps

| Erreur | Cause |
| --- | --- |
| `TimestampsNotSupported` | Le GPU ne sait pas mesurer le temps. Demander d'abord à `TimestampPool::is_supported` |
| `TimestampPoolFull` | Plus de `write_timestamp` que la taille donnée à `TimestampPool::new`. L'agrandir, ou appeler `reset_timestamps` au début de la frame |

`MemoryInvalidOffset`, `BufferAlreadyBound`, `ImageAlreadyBound`, `DeviceNoSuitableMemoryType`, `DescriptorSetLayoutFlagsMismatch` et `CommandPoolNoBufferCreated` concernent surtout ceux qui utilisent les [wrappers](10-wrappers.md).

## Les validation layers

Elles s'activent avec [`DebuggerDescription`](03-demarrage.md#debuggerdescription), et viennent du SDK Vulkan.

Un message contient un identifiant en `VUID-…`, comme `VUID-vkCmdDraw-None-02859`. Cherche-le dans la [spécification](https://docs.vulkan.org/spec/latest/) : tu y trouveras la règle exacte.

### Je ne vois aucun message

1. `debugger` vaut-il bien `Some(…)` ?
2. Ton programme installe-t-il un abonné `tracing`, avant de créer l'instance ?
3. Le niveau affiché par l'abonné comprend-il `warn` et `error` ?

### Vérifier les barrières

Les layers ne contrôlent pas les barrières par défaut, car c'est lent. Active ce contrôle quand une image scintille ou qu'un buffer contient par moments d'anciennes valeurs. Sous PowerShell :

```powershell
$env:VK_LAYER_ENABLES = "VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT"
cargo run
```

L'outil Vulkan Configurator, fourni avec le SDK, fait la même chose avec des cases à cocher. Ses messages commencent par `SYNC-HAZARD` : `WRITE_AFTER_READ` signifie qu'une écriture n'attend pas une lecture précédente. La [documentation des layers](https://github.com/KhronosGroup/Vulkan-ValidationLayers/blob/main/docs/syncval_usage.md) explique les autres.

## Que faire quand…

### Rien ne s'affiche, sans aucune erreur

1. Change la couleur du fond. Si elle ne change pas à l'écran, le problème est dans la [boucle de frames](08-fenetre-et-frames.md#une-frame), pas dans le dessin.
2. Mets `cull_mode: VkCullModeFlags::empty()`. Si l'objet apparaît, ses sommets tournent dans le mauvais sens.
3. Vérifie que `y` pointe vers le bas, et que la profondeur est entre 0 et 1, avec 1 tout près et 0 au plus loin.
4. Vérifie que `set_viewport_and_scissor` est appelé.
5. Capture une frame avec [RenderDoc](https://renderdoc.org/) : il montre les sommets avant et après le vertex shader.

### L'image est trop sombre ou trop claire

Les couleurs sont converties en sRGB zéro ou deux fois. Le swapchain est-il en `_SRGB` (`swap_chain.format()`) ? Les textures de couleur aussi ? Le shader ne doit alors faire aucune conversion.

### Le programme se bloque

Une attente ne se termine pas. Les causes courantes sont dans [Les pièges](08-fenetre-et-frames.md#les-pièges) : une fence remise à zéro sans envoi, ou une image acquise et jamais présentée.

### `VK_ERROR_DEVICE_LOST`

Le GPU a planté ou n'a pas répondu à temps. Corrige d'abord tous les messages des validation layers. Cherche ensuite un objet détruit trop tôt, un indice qui sort d'un buffer ou une boucle sans fin dans un shader.

### Un message à la fermeture du programme

Un objet encore utilisé par le GPU a été détruit. Appelle `Device::wait_idle` dans le `Drop` de ton renderer.

### Cela marche chez moi, pas sur un autre PC

- Le programme demande-t-il les validation layers en release ? Il faut `debugger: None`.
- Les fichiers `.spv` sont-ils livrés avec lui ?
- Affiche les limites et les options avec [`PhysicalDevice`](03-demarrage.md#physicaldevice), et compare. La [base de Vulkan](https://vulkan.gpuinfo.org/) donne celles de presque tous les GPU.
