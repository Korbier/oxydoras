# 11. Render graph

[Sommaire](README.md) · Précédent : [Éclairage Phong](10-phong.md) · Suivant : [imgui](12-imgui.md)

## But

Décrire chaque passe par ce qu'elle lit et ce qu'elle écrit, et laisser le moteur en déduire les barrières et les images temporaires.

## Ce qu'on a déjà

Plus qu'il n'y paraît :

- [`transition_image_layout`](../../oxydoras-vulkan/src/toolkit/command/command_buffer.rs) connaît la disposition actuelle d'une image et calcule la bonne barrière. **La partie la plus difficile d'un render graph est déjà faite.**
- Le trait `ImageResource` réunit les images ordinaires et celles du swapchain.
- `begin_rendering` ne demande ni render pass ni framebuffer.

Il reste à organiser les passes, et à savoir quelle disposition demander.

> **Écrit le 26 décembre 2026**, dans [`render/graph`](../../oxydoras-core/src/render/graph/mod.rs), un peu autrement que ci-dessous : les passes sont des objets `Pass`, ajoutés une fois au démarrage, et non des closures à chaque frame. Le [programme](programme.md#j9--plusieurs-passes-en-cours) dit pourquoi. Il n'y a pas encore de retrait des passes inutiles.

## Quand l'écrire

Quand il y a **trois passes réelles** : la scène en HDR, le tone mapping et imgui. Avant, on devinerait l'interface. Après une dizaine, le portage serait pénible.

## Une version minimale

```rust
/// Une image du graphe. Un simple numéro : la vraie image n'est connue qu'à l'exécution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageId(usize);

/// Ce qu'une passe fait d'une image. Le graphe en déduit la disposition, donc la barrière.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageUse {
    ColorAttachment,
    DepthAttachment,
    Sampled,
    TransferSource,
    TransferDestination,
}

type Record<'a> = Box<dyn FnOnce(&CommandBuffer) -> Result<(), VkError> + 'a>;

pub struct Pass<'a> {
    name: &'static str,
    reads: Vec<(ImageId, ImageUse)>,
    writes: Vec<(ImageId, ImageUse)>,
    record: Record<'a>,
}

#[derive(Default)]
pub struct RenderGraph<'a> {
    images: Vec<&'a dyn ImageResource>,
    passes: Vec<Pass<'a>>,
}
```

Une passe s'ajoute avec son nom, ses lectures, ses écritures, et une closure qui enregistre ses commandes. Le graphe se reconstruit **à chaque frame** : quelques `Vec`, un coût négligeable, et une passe s'active avec un simple `if`.

```rust
impl<'a> RenderGraph<'a> {
    /// Une image créée ailleurs : swapchain, profondeur, cible d'un effet.
    pub fn import(&mut self, image: &'a dyn ImageResource) -> ImageId {
        self.images.push(image);
        ImageId(self.images.len() - 1)
    }

    /// Retire les passes dont personne ne lit le résultat, en remontant depuis `output`.
    fn cull(&mut self, output: ImageId) {
        let mut needed = vec![false; self.images.len()];
        needed[output.0] = true;

        for index in (0..self.passes.len()).rev() {
            let pass = &self.passes[index];
            if pass.writes.iter().any(|(image, _)| needed[image.0]) {
                pass.reads.iter().for_each(|(image, _)| needed[image.0] = true);
            } else {
                self.passes.remove(index);
            }
        }
    }

    /// Enregistre les passes dans l'ordre où elles ont été ajoutées, avec les barrières entre elles.
    pub fn execute(mut self, commands: &CommandBuffer, output: ImageId) -> Result<(), VkError> {
        self.cull(output);
        for pass in self.passes {
            tracing::trace!(pass = pass.name, "enregistrement");
            for (image, usage) in pass.reads.iter().chain(&pass.writes) {
                commands.transition_image_layout(self.images[image.0], usage.layout());
            }
            (pass.record)(commands)?;
        }
        Ok(())
    }
}

impl ImageUse {
    fn layout(self) -> VkImageLayout {
        match self {
            Self::ColorAttachment => VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            Self::DepthAttachment => VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
            Self::Sampled => VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
            Self::TransferSource => VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
            Self::TransferDestination => VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
        }
    }
}
```

En une cinquantaine de lignes, on a déjà les barrières automatiques et le retrait des passes inutiles.

## Pas de tri automatique

La plupart des articles, dont le [tutoriel de Khronos](https://docs.vulkan.org/tutorial/latest/Building_a_Simple_Engine/Engine_Architecture/05_rendering_pipeline.html), trient les passes selon leurs dépendances et créent un sémaphore pour chacune. Je ne ferais ni l'un ni l'autre :

- **Avec une seule queue, tout s'exécute dans l'ordre d'envoi.** Une barrière suffit, un sémaphore ne sert qu'entre deux queues.
- **L'ordre d'écriture est déjà un ordre valide.** On lit ce qu'une passe précédente a produit. Lire une image que personne n'a encore écrite devient une erreur facile à détecter.
- **Le code se lit dans l'ordre où le GPU l'exécute.** Pour un moteur qui sert à comprendre, c'est décisif.

Réordonner sert à placer du travail entre une écriture et sa lecture, pour que le GPU n'attende pas. [Ce billet](https://themaister.net/blog/2017/08/15/render-graphs-and-vulkan-a-deep-dive/) l'explique très bien, et montre aussi la complexité que cela apporte.

## Les étapes suivantes

Dans l'ordre où elles deviennent utiles :

1. **Les images temporaires.** `graph.create_image("hdr", format, size)` au lieu de les créer à la main. Le graphe les prend dans une réserve, indexée par format et taille, et les rend à la fin. Au changement de taille de la fenêtre, la réserve se vide par la file de destruction.
2. **Les attachements.** Le graphe appelle lui-même `begin_rendering`, et choisit entre effacer et conserver : la première passe qui écrit efface, les suivantes gardent.
3. **Les noms.** `vkCmdBeginDebugUtilsLabelEXT` autour de chaque passe : une capture RenderDoc devient lisible, et la validation cite la passe fautive.
4. **Les durées.** Deux timestamps par passe, affichés dans imgui.
5. **Les buffers**, avec les compute shaders. `buffer_barrier` demande les deux usages, donc le graphe devra retenir le dernier usage de chaque buffer, ce que toolkit fait seulement pour les images.
6. **Regrouper les barrières.** Une seule commande avant chaque passe au lieu d'une par image. À ne faire que sur mesure : le gain est faible avec dix passes.

**Partager la mémoire entre images temporaires** (*aliasing*) est la fonctionnalité vedette de [Frostbite](https://www.gdcvault.com/play/1024612/FrameGraph-Extensible-Rendering-Architecture-in). Elle rapporte avec des dizaines de cibles en 4K. Ici, réutiliser l'image entière grâce à la réserve en donne l'essentiel.

## Les passes prévues

| Passe | Lit | Écrit | Fiche |
| --- | --- | --- | --- |
| `shadow` | | carte d'ombre | [15](15-ensuite.md#ombres) |
| `opaque` | carte d'ombre | `hdr`, `depth` | [10](10-phong.md) |
| `transparent` | carte d'ombre | `hdr`, `depth` (test seul) | [09](09-gltf.md) |
| `tonemap` | `hdr` | swapchain | ici |
| `imgui` | | swapchain | [12](12-imgui.md) |

Les envois de ressources de la [fiche 08](08-streaming.md) restent **avant** le graphe. Ils ne font pas partie de l'image, et leur nombre change à chaque frame.

## HDR et tone mapping

- La scène se dessine en `VK_FORMAT_R16G16B16A16_SFLOAT`, où une couleur peut dépasser 1.
- Une passe couvre l'écran d'un seul triangle, sans vertex buffer, et ramène les couleurs entre 0 et 1. Commencer par la courbe de Reinhard, `c / (1 + c)`, puis ACES ou AgX.
- Sur un GPU intégré, `VK_FORMAT_B10G11R11_UFLOAT_PACK32` divise par deux la bande passante. Il n'a pas de canal alpha, ce qui convient à une image finale. À vérifier avec `vkGetPhysicalDeviceFormatProperties`, à ajouter au binding.

## Pièges

- **Une closure qui change une disposition elle-même.** Le graphe ne le sait pas. Dans une passe, on dessine, et c'est tout.
- **Une image lue et écrite par la même passe.** Les deux usages demandent deux dispositions. Le refuser, avec le nom de la passe dans l'erreur.
- **`cull` suppose qu'une passe qui écrit une image la complète**, sans l'effacer. C'est vrai pour imgui, qui dessine par-dessus. Le résultat est donc juste, mais il garde parfois une passe inutile.
- **Le swapchain à la fin.** Après le graphe, il reste la transition vers `PRESENT_SRC_KHR`. Une passe `present` sans commande est la façon la plus propre de l'exprimer.
- **Un graphe qui décide de tout.** S'il commence à connaître les matériaux ou les objets, il a trop grossi.

## Fini quand

- **Tests sans GPU** : les passes gardées et retirées, l'erreur sur une lecture sans écriture.
- **Test avec lavapipe** : trois passes enchaînées, avec la validation de synchronisation.
- **Exemple `010`** : la scène avec HDR, et une passe de débogage qui affiche la profondeur, activée depuis imgui.
