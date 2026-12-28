# 08. Streaming

[Sommaire](README.md) · Précédent : [Ressources et matériaux](07-ressources-et-materiaux.md) · Suivant : [Chargement glTF](09-gltf.md)

## But

Charger une grosse scène pendant que le jeu tourne, sans qu'une seule frame ne s'allonge.

**Avancement.** L'envoi au GPU par morceaux est fait : `renderer.upload_budget`, `AssetState` et `Assets::progress`. Le code réel est dans [`gpu_textures.rs`](../../oxydoras-core/src/rendering/gpu/gpu_textures.rs) et [`gpu_meshes.rs`](../../oxydoras-core/src/rendering/gpu/gpu_meshes.rs). Le thread de chargement aussi, dans [`loader.rs`](../../oxydoras-core/src/rendering/asset/loader.rs). La demande par le dessin et les priorités sont dans [`priority.rs`](../../oxydoras-core/src/rendering/asset/priority.rs) et [`loading.rs`](../../oxydoras-core/src/rendering/asset/loading.rs), et le chargement d'une pièce dans [`loading_group.rs`](../../oxydoras-core/src/scene/loading_group.rs). Les choix sont dans [le programme](programme.md#j8--sans-accroc-fait).

## Ce qu'on a déjà

- `transfer_buffer_to_image_region` et [`BufferImageRegion`](../../oxydoras-ext-vulkan/src/toolkit/command/image_copy.rs) : copier quelques lignes d'une image, niveau par niveau. Écrits pour cette fiche.
- `transfer_buffer_to_buffer` et `buffer_barrier` : le test [`030_buffer_rewrite.rs`](../../oxydoras-ext-vulkan/tests/030_buffer_rewrite.rs) donne le modèle.
- `MemoryAccess::CpuWrite` pour le buffer de passage, `MemoryAccess::Gpu` pour la destination.
- `Device::memory_budgets`, pour savoir combien de mémoire il reste.

## Le trajet

```mermaid
flowchart LR
    file["fichier"] -->|"thread de chargement"| ram["octets décodés, mipmaps comprises"]
    ram -->|"canal borné"| queue["file d'envoi"]
    queue -->|"quelques Mio par frame"| staging["buffer de passage"]
    staging -->|"copie par le GPU"| image["image"]
    image -->|"complète"| ready["place bindless, Ready"]
```

Chaque ressource passe par `Loading`, puis `Ready` ou `Failed`. Tant qu'elle n'est pas prête, le renderer met un substitut : la texture blanche, ou rien du tout pour un mesh.

## Du fichier à la RAM

**Fait, un peu autrement.** Le handle retient sa recette, un chemin ou une fonction, et le thread reçoit une fonction à appeler : il sert aussi bien aux textures qu'aux meshes et aux modèles. Au lieu d'un canal borné, il fait une pause quand 256 Mio attendent le GPU. Le code qui suit est le modèle de départ.

```rust
pub struct LoadRequest {
    pub texture: Handle<Texture>,
    pub path: PathBuf,
}

/// Des octets prêts à copier : décodés, mipmaps comprises. Aucun objet Vulkan, donc `Send`.
pub struct TextureData {
    pub format: VkFormat,
    pub width: u32,
    pub height: u32,
    /// Un `Vec` par niveau de mipmap, du plus grand au plus petit.
    pub levels: Vec<Vec<u8>>,
}

pub struct Loaded {
    pub texture: Handle<Texture>,
    pub result: Result<TextureData, LoadError>,
}

pub fn spawn_loader() -> (Sender<LoadRequest>, Receiver<Loaded>) {
    let (request_sender, requests) = unbounded::<LoadRequest>();
    // Bornée : si le GPU ne suit pas, le chargement attend au lieu de remplir la RAM.
    let (loaded_sender, loaded) = bounded(8);

    thread::Builder::new()
        .name("asset-loader".into())
        .spawn(move || {
            // Les deux boucles s'arrêtent seules quand le moteur laisse partir son côté du canal.
            for LoadRequest { texture, path } in requests {
                let result = decode_texture(&path);
                if loaded_sender.send(Loaded { texture, result }).is_err() {
                    break;
                }
            }
        })
        .expect("le système refuse de créer un thread");
    (request_sender, loaded)
}
```

- **Un thread suffit pour commencer.** Le décodage des PNG est le plus lent. S'il devient la limite, plusieurs threads peuvent lire le même canal de demandes : `crossbeam-channel` le permet tel quel.
- **Le canal borné** règle la mémoire. Sans lui, une scène de 4 Gio pourrait se retrouver entière en RAM en attendant le GPU.
- **Des priorités ?** Pas au début. Ensuite, trier les demandes par distance à la caméra.

## Les mipmaps

Toolkit ne sait pas les créer sur le GPU, et c'est documenté. Il faudrait `vkCmdBlitImage`, absent du binding, et une disposition par niveau, alors que `TrackedLayout` en suit une seule pour toute l'image. Deux solutions sans rien changer à toolkit :

| Solution | Avantages | Inconvénients |
| --- | --- | --- |
| **Les calculer dans le thread de chargement** | Simple, marche avec tous les fichiers | Un tiers de données en plus, un peu de CPU |
| **Les préparer à l'avance dans un fichier KTX2** | Rien à calculer, et compression BC7 possible | Un outil et une étape de plus |

Commencer par la première, puis passer à la seconde pour les vraies scènes. **BC7 divise la mémoire et la bande passante par quatre**, ce qui compte double sur un GPU intégré, qui partage la RAM avec le CPU. `image_copy` gère déjà ses blocs de 4 pixels. Il faudra activer `texture_compression_bc` dans `DeviceDescription`.

**Attention à la moyenne.** Une texture de couleur est en sRGB. Il faut convertir en linéaire, faire la moyenne, puis reconvertir. Sans cela, les textures s'assombrissent en s'éloignant.

## De la RAM au GPU

**Déjà dans core.** [`Staging`](../../oxydoras-core/src/rendering/gpu/staging.rs), dans `RenderFrame::staging` : un par frame en vol, séparé de l'arène. Il grandit selon les besoins, mais `GpuMeshes` et `GpuTextures` s'arrêtent au budget de la frame.

Un buffer de passage par frame en vol, de taille fixe. **Sa taille est le budget de la frame** : quand il est plein, on s'arrête et on reprend à la suivante.

```rust
/// Le budget d'envoi d'une frame. Un par frame en vol, vidé après sa fence.
pub struct Staging {
    buffer: Buffer,
    size: u64,
    used: u64,
}

impl Staging {
    /// Un multiple de la taille d'un pixel de 1, 2, 4, 8 ou 16 octets, comme d'un bloc BC1 à BC7.
    const ALIGNMENT: u64 = 16;

    fn free_rows(&self, row_size: usize) -> u32 {
        (self.size.saturating_sub(self.used.next_multiple_of(Self::ALIGNMENT)) / row_size as u64) as u32
    }

    fn push(&mut self, bytes: &[u8]) -> Result<u64, VkError> {
        let offset = self.used.next_multiple_of(Self::ALIGNMENT);
        self.buffer.write_at(offset, bytes)?;
        self.used = offset + bytes.len() as u64;
        Ok(offset)
    }
}
```

Chaque texture retient où elle en est :

```rust
/// Une texture en cours d'envoi, reprise à chaque frame là où elle s'était arrêtée.
pub struct TextureUpload {
    image: Image,
    data: Arc<TextureData>,
    level: u32,
    next_row: u32,
}

impl TextureUpload {
    /// Copie des lignes entières tant que `staging` a de la place. `true` : la texture est complète, prête pour les shaders.
    ///
    /// Formats non compressés. Pour BC7, compter par lignes de blocs de 4 pixels.
    pub fn advance(&mut self, commands: &CommandBuffer, staging: &mut Staging) -> Result<bool, VkError> {
        commands.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);

        while let Some(level) = self.data.levels.get(self.level as usize) {
            let height = (self.data.height >> self.level).max(1);
            let row_size = level.len() / height as usize;
            let row_count = staging.free_rows(row_size).min(height - self.next_row);
            if row_count == 0 {
                return Ok(false);
            }

            let first = self.next_row as usize * row_size;
            let buffer_offset = staging.push(&level[first..first + row_count as usize * row_size])?;
            let region = BufferImageRegion { buffer_offset, first_row: self.next_row, row_count, mip_level: self.level, layer: 0 };
            commands.transfer_buffer_to_image_region(staging.buffer(), &self.image, &region)?;

            self.next_row += row_count;
            if self.next_row == height {
                (self.level, self.next_row) = (self.level + 1, 0);
            }
        }

        commands.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
        Ok(true)
    }
}
```

- L'image reste en `TRANSFER_DST_OPTIMAL` pendant toutes les frames nécessaires. La transition répétée au début de chacune place la barrière entre deux copies.
- **Rien ne la lit avant la fin.** On n'écrit sa place dans le tableau bindless qu'après la dernière copie. La frame qui la termine peut déjà l'utiliser, car la barrière vers `SHADER_READ_ONLY_OPTIMAL` est dans le même command buffer.
- Cet extrait a tourné sur lavapipe : 32 × 32 pixels et 6 niveaux de mipmap, avec un budget de 1000 octets, en 6 envois.

**Quel budget ?** Partir de 8 Mio par frame, soit environ 480 Mio par seconde à 60 images par seconde. Puis régler avec un curseur imgui, en regardant le temps du GPU.

## Les meshes

Même principe, avec `VkBufferCopy` vers les gros buffers de la [fiche 07](07-ressources-et-materiaux.md#la-géométrie-partagée). La plage visée n'est lue par personne : elle est neuve, ou sortie de la file de destruction. Pas de barrière **avant** la copie, donc. Une seule **après** toutes les copies de la frame :

- de `(TRANSFER, TRANSFER_WRITE)`
- vers `(VERTEX_INPUT, VERTEX_ATTRIBUTE_READ | INDEX_READ)`.

`buffer_barrier` couvre le buffer entier, donc retarde aussi les dessins des autres meshes jusqu'à la fin des copies. Avec un budget de quelques Mio, cela ne se verra pas.

## GPU intégré : éviter la copie ?

Sur ton GPU, toute la mémoire est la même RAM. On pourrait écrire directement dans la destination, sans buffer de passage. C'est vrai pour les buffers, et VMA sait le proposer. Mais :

- les textures ont besoin de la copie quoi qu'il arrive, car le GPU les range dans son propre ordre ;
- cela ferait deux chemins à tester, alors que la cible est la majorité des PC.

Je garderais donc un seul chemin, et je n'y reviendrais qu'avec une mesure en main.

## Annuler

Quitter une scène pendant qu'elle charge est le cas le plus oublié :

- une demande encore dans le canal : le thread la traite pour rien, et le handle périmé fait ignorer le résultat ;
- une texture à moitié envoyée : ses copies sont peut-être en cours sur le GPU. `TextureUpload` part dans la file de destruction, comme le reste.

## Pièges

- **Décoder dans le thread de rendu.** Une texture 4K en PNG demande souvent plus de temps que toute une frame.
- **Une ligne plus grande que le budget.** `advance` ne progresserait jamais. Une ligne de 16 384 pixels fait 64 Kio : refuser un budget plus petit, à la création.
- **Un `submit` à part avec `wait_idle` pour chaque texture.** C'est la version des tutoriels, qui bloque tout le GPU. Les copies vont dans le command buffer de la frame.
- **Une texture, puis ses mipmaps, puis la suivante.** Montrer d'abord les petits niveaux donne une image floue qui s'affine, bien plus agréable. Cela demande une vue par niveau, ou `min_lod` : un raffinement pour plus tard.

## Fini quand

- **Tests** : une texture envoyée en plusieurs frames, relue et comparée octet par octet ; une annulation en cours de route ; un fichier illisible.
- **Exemple** : une scène de plusieurs centaines de Mio arrive pendant qu'on se déplace. Un graphe imgui montre la durée des frames : aucune ne dépasse deux fois la moyenne.
