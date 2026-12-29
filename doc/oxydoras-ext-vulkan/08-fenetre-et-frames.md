# 08. Fenêtre et frames

[Sommaire](README.md) · Précédent : [Descriptor sets](07-descriptor-sets.md) · Suivant : [Erreurs et dépannage](09-erreurs.md)

Une fenêtre n'a pas une image, mais plusieurs : pendant que l'une est affichée, on dessine dans une autre. Cet ensemble est le **swapchain**.

## SwapChain

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::Context;
use oxydoras_ext_vulkan::toolkit::swap_chain::{SwapChain, SwapChainDescription};

fn create_swap_chain(context: &Context, width: u32, height: u32) -> Result<SwapChain, VkError> {
    let description = SwapChainDescription {
        width,
        height,
        vsync: true,
        old_swap_chain: None,
    };
    SwapChain::new(context.device(), context.surface(), &description)
}
```

`SwapChain` choisit le reste selon ce que la fenêtre accepte :

| Réglage | Choix |
| --- | --- |
| Format | sRGB si possible. `swap_chain.format()` le donne : crée les pipelines avec lui |
| Présentation | Avec `vsync`, `FIFO`. Sans, `MAILBOX`, sinon `IMMEDIATE`, sinon `FIFO` |
| Taille | Celle de la fenêtre. Utilise `extent2d()`, qui peut différer de la taille demandée |
| Nombre d'images | Une de plus que le minimum de la surface. Davantage ajouterait du retard entre le clavier et l'écran |

**Deux nombres à ne pas confondre.** Les *frames en vol* sont celles que le CPU prépare en avance : deux dans les exemples de cette page, trois par défaut dans `oxydoras-core`. Les *images du swapchain* dépendent de la fenêtre, et leur ordre n'est pas garanti. Ce que tu crées une fois par frame se compte avec le premier.

## Une frame

```mermaid
sequenceDiagram
    participant C as CPU
    participant G as GPU
    participant E as Écran
    C->>C: finished.wait_for, la frame est libre
    C->>E: acquire, demande une image
    C->>C: enregistre les commandes
    C->>G: submit
    E-->>G: acquired, l'image est libre
    G->>G: dessine
    G-->>C: finished
    G-->>E: present_semaphore, le dessin est fini
    C->>E: present
```

`present` est appelé juste après `submit`, sans attendre le GPU : c'est la présentation elle-même qui attend `present_semaphore`.

Voici une boucle complète, qui efface la fenêtre :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::Context;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::context::queue::{PresentStatus, SubmitDescription};
use oxydoras_ext_vulkan::toolkit::swap_chain::SwapChain;
use oxydoras_ext_vulkan::toolkit::sync::fence::{Fence, FenceDescription};
use oxydoras_ext_vulkan::toolkit::sync::semaphore::Semaphore;
use oxydoras_ext_vulkan::toolkit::vk::{VkCommandBufferLevel, VkImageLayout, VkPipelineStageFlags, VkRenderingAttachmentInfo};

/// Ce qui appartient à une frame en vol, réutilisé quand le GPU a fini.
struct Frame {
    commands: CommandBuffer,
    /// Signalé quand l'image demandée est libre.
    acquired: Semaphore,
    /// Signalée quand le GPU a fini la frame.
    finished: Fence,
}

impl Frame {
    fn new(device: &Device, command_pool: &CommandPool) -> Result<Self, VkError> {
        Ok(Self {
            commands: command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?,
            acquired: Semaphore::new(device)?,
            // Déjà signalée : la toute première attente ne bloque pas.
            finished: Fence::new(device, &FenceDescription { signaled: true })?,
        })
    }
}

struct Renderer {
    frames: Vec<Frame>,
    next_frame: usize,
    swap_chain: SwapChain,
    /// À mettre à `true` quand la fenêtre change de taille.
    needs_recreation: bool,
    context: Context,
}

impl Renderer {
    fn new(context: Context, swap_chain: SwapChain, frame_count: usize) -> Result<Self, VkError> {
        let device = context.device();
        let command_pool = CommandPool::new(device, &CommandPoolDescription::new(device.graphic_queue().queue_family_index()))?;
        let frames = (0..frame_count).map(|_| Frame::new(device, &command_pool)).collect::<Result<Vec<_>, _>>()?;
        Ok(Self { frames, next_frame: 0, swap_chain, needs_recreation: false, context })
    }

    /// `width` et `height` : la taille actuelle de la fenêtre.
    fn draw(&mut self, width: u32, height: u32) -> Result<(), VkError> {
        let device = self.context.device();

        if self.needs_recreation {
            match self.swap_chain.recreate(device, width, height) {
                Ok(()) => self.needs_recreation = false,
                Err(VkError::SwapChainZeroExtent) => return Ok(()), // fenêtre réduite : rien à dessiner
                Err(error) => return Err(error),
            }
        }

        // 1. Le GPU a-t-il fini la dernière frame qui utilisait ces objets ?
        let frame = &self.frames[self.next_frame];
        frame.finished.wait_for(u64::MAX)?;

        // 2. Demander une image. Sans image, sortir avant `reset` : rien ne signalerait plus la fence.
        let Some(index) = self.swap_chain.acquire(&frame.acquired)? else {
            self.needs_recreation = true;
            return Ok(());
        };
        frame.finished.reset()?;

        // 3. Dessiner.
        let image = self.swap_chain.image(index);
        let commands = &frame.commands;
        commands.begin()?;
        commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(&self.swap_chain.extent2d(), None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), [0.1, 0.1, 0.2, 1.0])]);
        // ... les dessins, ici
        commands.end_rendering();
        commands.transition_image_layout(image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        commands.end()?;

        // 4. Envoyer : attendre l'image, puis prévenir la présentation et le CPU.
        let submission = SubmitDescription {
            command_buffers: &[commands],
            wait_semaphores: &[(&frame.acquired, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT)],
            signal_semaphores: &[image.present_semaphore()],
        };
        device.graphic_queue().submit(&submission, Some(&frame.finished))?;

        // 5. Présenter.
        if device.present_queue().present(&self.swap_chain, index)? == PresentStatus::SwapChainOutdated {
            self.needs_recreation = true;
        }
        self.next_frame = (self.next_frame + 1) % self.frames.len();
        Ok(())
    }
}

impl Drop for Renderer {
    /// Les objets se détruisent seuls, mais le GPU doit avoir fini de s'en servir.
    fn drop(&mut self) {
        if let Err(error) = self.context.device().wait_idle() {
            eprintln!("échec de l'attente du GPU : {error}");
        }
    }
}
```

L'exemple [`2001_triangle_toolkit`](../../oxydoras-example/examples/2001_triangle_toolkit/renderer.rs) est la même boucle avec un triangle et une vraie fenêtre.

### Les pièges

| Piège | Ce qui se passe | Règle |
| --- | --- | --- |
| `reset` avant `acquire` | Le programme se bloque pour toujours si `acquire` ne donne pas d'image | `reset` seulement quand un `submit` va suivre |
| Acquérir sans présenter | Le swapchain finit par ne plus avoir d'image, et `acquire` ne revient plus | Présenter chaque image acquise |
| Un sémaphore de présentation par frame | Il peut encore servir quand on le réutilise | Prendre `image.present_semaphore()` : il y en a un par image |
| Attendre à `TOP_OF_PIPE` | Le GPU change l'image avant qu'elle soit libre | Attendre à `COLOR_ATTACHMENT_OUTPUT` |

## Quand la fenêtre change

- `acquire` renvoie `None`, ou `present` renvoie `SwapChainOutdated` : le swapchain ne convient plus. Appelle `recreate`.
- `recreate` attend que le GPU ait tout fini, puis remplace le swapchain en gardant ses réglages.
- **Fenêtre réduite** : sa taille est nulle, et `recreate` renvoie `SwapChainZeroExtent`. Ce n'est pas une vraie erreur. Arrête de dessiner, et réessaie quand la fenêtre est rouverte.
- Le format ne change normalement pas, donc les pipelines restent valables. Les images à la taille de la fenêtre, comme la profondeur, sont à recréer aussi :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::swap_chain::SwapChain;
use oxydoras_ext_vulkan::toolkit::vk::{VkExtent3D, VkFormat, VkImageUsageFlags};

fn resize(device: &Device, swap_chain: &mut SwapChain, depth: &mut Image, width: u32, height: u32) -> Result<(), VkError> {
    swap_chain.recreate(device, width, height)?;

    // `recreate` a attendu le GPU : l'ancienne image de profondeur ne sert plus.
    let description = ImageDescription {
        format: VkFormat::VK_FORMAT_D32_SFLOAT,
        extent: VkExtent3D::from(swap_chain.extent2d()),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT,
        ..Default::default()
    };
    *depth = Image::new(device, &description, MemoryAccess::Gpu)?;
    Ok(())
}
```

Windows envoie beaucoup de changements de taille d'affilée. Note seulement qu'il y en a eu un, et recrée au prochain dessin.

## SwapChainImage

Une image du swapchain, donnée par `swap_chain.image(index)`. Elle appartient au swapchain : il ne faut ni la créer ni la garder.

| Méthode | Pour |
| --- | --- |
| `image_view_handle()` | La donner à `VkRenderingAttachmentInfo::color` |
| `present_semaphore()` | La signaler à la fin du dessin |
| `current_layout()` | Connaître sa disposition, avec le trait [`ImageResource`](05-commandes.md#imageresource) |

Elle ne sert qu'à dessiner. Pour copier son contenu ou le lire dans un shader, dessine d'abord dans une `Image`.

## SwapChainSupportDetails et SwapChainSelector

`SwapChain::new` s'en sert pour toi. Ils restent accessibles pour savoir ce que la fenêtre propose, par exemple dans un menu d'options :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::Context;
use oxydoras_ext_vulkan::toolkit::swap_chain::swap_chain_selector::SwapChainSelector;
use oxydoras_ext_vulkan::toolkit::swap_chain::swap_chain_support_details::SwapChainSupportDetails;
use oxydoras_ext_vulkan::toolkit::vk::VkPresentModeKHR;

/// Désactiver la vsync changerait-il quelque chose ?
fn can_disable_vsync(context: &Context) -> Result<bool, VkError> {
    let details = SwapChainSupportDetails::new(context.device().physical_device(), context.surface())?;
    Ok(SwapChainSelector::select_present_mode(&details, false) != VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR)
}
```

## Pour aller plus loin

- Tests : [`016_toolkit_swapchain.rs`](../../oxydoras-ext-vulkan/tests/016_toolkit_swapchain.rs), [`029_frames.rs`](../../oxydoras-ext-vulkan/tests/029_frames.rs)
- Khronos : [Rendering and presentation](https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/03_Drawing/02_Rendering_and_presentation.html), [Frames in flight](https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/03_Drawing/03_Frames_in_flight.html), et [pourquoi un sémaphore par image](https://docs.vulkan.org/guide/latest/swapchain_semaphore_reuse.html)
- Vulkan : [`VK_KHR_swapchain`](https://docs.vulkan.org/refpages/latest/refpages/source/VK_KHR_swapchain.html), [`VkPresentModeKHR`](https://docs.vulkan.org/refpages/latest/refpages/source/VkPresentModeKHR.html)
