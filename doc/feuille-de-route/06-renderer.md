# 06. Renderer

[Sommaire](README.md) · Précédent : [Snapshot de scène](05-snapshot.md) · Suivant : [Ressources et matériaux](07-ressources-et-materiaux.md)

## But

Transformer un snapshot en image, avec plusieurs frames en vol, sans jamais détruire ni modifier ce que le GPU lit encore.

## Ce qu'on a déjà

- La boucle complète dans l'exemple [`001`](../../oxydoras-example/examples/001_triangle_toolkit/renderer.rs) et le test [`029_frames.rs`](../../oxydoras-vulkan/tests/029_frames.rs) : fence, `acquire`, `submit`, `present`, recréation.
- `SwapChainImage::present_semaphore`, un par image, et la règle pour ne pas bloquer : sans image, ne pas remettre la fence à zéro.
- `VkRenderingAttachmentInfo::depth`, `PipelineDescription::rendering_depth_attachment_format` : tout est prêt pour la profondeur, et le test `027` la montre.
- `DescriptorPool::reset`, qui vide un pool d'un coup.

Il manque ce qui est propre à un moteur : où ranger les données de chaque frame, et quand détruire.

## Une frame en vol

```rust
/// Ce qui appartient à une frame en vol. Libre de nouveau quand `finished` est signalée.
pub struct Frame {
    pub commands: CommandBuffer,
    pub acquired: Semaphore,
    pub finished: Fence,
    /// Les données de cette frame : caméra, objets, matrices des squelettes, sommets d'imgui.
    pub arena: FrameArena,
    /// Le numéro de la frame dessinée avec ces objets.
    pub number: u64,
}
```

Deux frames suffisent : le CPU en prépare une pendant que le GPU dessine l'autre. Une troisième ajoute du retard entre la souris et l'écran, sans rien accélérer sur un GPU intégré.

**Ce qui se duplique, et ce qui ne se duplique pas.** C'est la question qui revient à chaque nouvelle ressource :

| Ressource | Combien | Pourquoi |
| --- | --- | --- |
| Écrite par le CPU à chaque frame (caméra, objets, os) | Une par frame en vol | Le GPU lit encore la précédente |
| Écrite par le GPU seulement (profondeur, image HDR) | Une seule | Les frames passent l'une après l'autre sur la queue. `transition_image_layout` place la barrière entre les deux |
| Jamais modifiée (meshes, textures) | Une seule | Tout le monde lit |
| Sémaphore de présentation | Un par image du swapchain | Déjà fait par toolkit |

## Les données par frame

Un buffer par donnée et par frame donnerait des dizaines de petits buffers. Un seul grand buffer par frame, rempli à la suite, fait le même travail :

```rust
/// Un buffer où l'on écrit à la suite, et que l'on reprend du début à la frame suivante.
pub struct FrameArena {
    buffer: Buffer,
    used: u64,
}

impl FrameArena {
    /// 256 octets conviennent aux uniform et aux storage buffers de tous les GPU.
    const ALIGNMENT: u64 = 256;

    pub fn new(device: &Device, size: u64) -> Result<Self, VkError> {
        let usage = VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_STORAGE_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT
            | VkBufferUsageFlags::VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT;
        let mut buffer = Buffer::new(device, &BufferDescription::new(size, usage), MemoryAccess::CpuWrite)?;
        buffer.map()?;
        Ok(Self { buffer, used: 0 })
    }

    /// Copie `values` et renvoie leur position. `Pod` refuse à la compilation un type qui contient du vide ou un pointeur.
    pub fn push<T: Pod>(&mut self, values: &[T]) -> Result<u64, VkError> {
        let offset = self.used.next_multiple_of(Self::ALIGNMENT);
        self.buffer.write_at(offset, values)?;
        self.used = offset + size_of_val(values) as u64;
        Ok(offset)
    }

    /// Seulement après la fence de la frame : le GPU ne lit plus rien ici.
    pub fn reset(&mut self) {
        self.used = 0;
    }
}
```

- Une seule allocation, un seul `map`, au démarrage.
- `reset` ne coûte rien.
- Le descriptor set de la frame pointe dans ce buffer avec `DescriptorResource::Buffer { buffer, offset, size }`. Les positions changent à chaque frame : le relier après la fence, quand le GPU ne lit plus ce set.
- `write_at` renvoie déjà `VkError::BufferWriteOutOfBounds` si le buffer est plein. La réponse : en créer un deux fois plus grand à la frame suivante, et confier l'ancien à la file de destruction.

**Fait autrement dans core.** [`FrameArena`](../../oxydoras-core/src/render/frame_arena.rs) crée le grand buffer tout de suite, sans perdre la frame, et garde le petit jusqu'à ce que le GPU ait fini : la file de destruction n'est pas nécessaire ici.

`bytemuck::Pod` ajoute une garantie que `Buffer::write` n'a pas : un type avec des octets de remplissage, donc décalé par rapport au shader, est refusé à la compilation.

## La destruction différée

Aujourd'hui, la seule façon sûre de détruire une texture est `wait_idle`, qui vide tout le pipeline et fait une saccade. Dès que des objets vont et viennent pendant le jeu, il faut une file :

```rust
/// Garde en vie ce dont le GPU se sert peut-être encore.
#[derive(Default)]
pub struct DeletionQueue {
    /// Dans l'ordre des frames : la plus ancienne devant.
    pending: VecDeque<(u64, Box<dyn Any>)>,
}

impl DeletionQueue {
    /// `last_frame` : la dernière frame qui a pu utiliser `object`.
    pub fn push(&mut self, last_frame: u64, object: impl Any) {
        self.pending.push_back((last_frame, Box::new(object)));
    }

    /// Détruit ce dont le GPU a fini de se servir. `completed_frame` vient de la fence que l'on vient d'attendre.
    pub fn collect(&mut self, completed_frame: u64) {
        while self.pending.front().is_some_and(|(last_frame, _)| *last_frame <= completed_frame) {
            self.pending.pop_front();
        }
    }
}
```

`Box<dyn Any>` accepte n'importe quel objet de toolkit, et son `Drop` fait le reste. C'est le grand avantage du RAII ici : la file n'a pas à savoir ce qu'elle contient.

**D'où vient `completed_frame`.** Après `frame.finished.wait_for(..)`, la frame dont le numéro est dans `frame.number` est terminée, et toutes celles d'avant aussi : il n'y a qu'une queue, et une fence attend tout ce qui a été envoyé avant elle.

L'alternative est un sémaphore « timeline », qui compte les frames. Il est plus élégant, mais ses fonctions ne sont pas dans le binding, et les fences suffisent avec une seule queue.

## Déroulé d'une frame

1. `wait_for_frame` : attendre la fence, puis `arena.reset()` et `deletion_queue.collect(frame.number)`.
2. *(la simulation tourne et remplit le snapshot)*
3. Recréer le swapchain si besoin, et les images qui ont sa taille.
4. `acquire`. Sans image, on s'arrête là.
5. Remettre la fence à zéro, `commands.begin()`.
6. Envoyer les ressources en attente, dans la limite du budget : [fiche 08](08-streaming.md).
7. Écrire caméra, objets et os dans l'arène.
8. Les passes : scène, puis tone mapping, puis imgui.
9. `end`, `submit`, `present`.

## La profondeur

- **Format** : `VK_FORMAT_D32_SFLOAT`, sans stencil. Le binding n'a pas encore `vkGetPhysicalDeviceFormatProperties` pour le vérifier, mais les GPU de PC le proposent.
- **Une seule image** pour toutes les frames, à la taille du swapchain, recréée avec lui. `recreate` attend déjà le GPU : l'ancienne peut partir aussitôt.
- **Appeler `transition_image_layout` à chaque frame**, même si la disposition ne change pas. C'est cette barrière qui empêche deux frames d'écrire ensemble dans la même image.
- **Plan proche à 0,1 m, pas à 0,001.** Presque toute la précision est perdue près de la caméra. La profondeur inversée règle ce problème : voir la [fiche 15](15-ensuite.md#profondeur-inversée).

## Dessiner sans fenêtre

`Context` demande une surface, et lavapipe n'en offre une qu'à travers `VK_EXT_headless_surface`. Pour que les tests de core restent simples :

- `Renderer::new(device: &Device, ..)` prend un `Device`, pas un `Context` ;
- la partie qui enregistre les passes reçoit **une cible** : une image, sa vue et sa taille ;
- le swapchain, `acquire` et `present` vivent dans une couche mince au-dessus, `WindowTarget`.

Les tests dessinent alors dans une `Image` ordinaire et relisent ses pixels, comme `022_toolkit_commands.rs`. `ImageResource` est déjà le trait commun entre `Image` et `SwapChainImage` : il ne lui manque que l'accès à la vue.

## Pièges

- **`Frame::number` et l'image du swapchain sont deux index différents.** Le premier va de 0 à 1, l'autre dépend du swapchain. Les confondre marche par hasard, puis casse sur une autre machine.
- **Modifier un descriptor set déjà lié** dans une frame en cours. Un set par frame en vol, ou du bindless.
- **Un command buffer abandonné en route.** `TrackedLayout` retient la dernière transition *enregistrée*. Si une erreur survient entre `begin` et `submit`, le suivi des images devient faux. Le plus simple : traiter toute erreur à ce stade comme fatale.
- **Un pool de commandes par frame** se vide en une fois et peut être plus rapide. À mesurer d'abord, `vkResetCommandPool` n'est pas dans le binding.

## Fini quand

- **Tests** : `DeletionQueue`, l'arène pleine, un cube devant un autre dessiné hors écran.
- **Validation de synchronisation** activée sur plusieurs dizaines de frames, sans message : `VK_LAYER_ENABLES=VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT`.
- Créer et détruire un objet à chaque frame ne fait grossir ni la mémoire (`Device::memory_budgets`), ni la durée d'une frame.
