# 02. À savoir

[Sommaire](README.md) · Précédent : [Structure du projet](01-structure.md) · Suivant : [Démarrage](03-demarrage.md)

Ces règles valent pour tous les objets. Les connaître évite l'essentiel des surprises.

## Le CPU et le GPU ne travaillent pas en même temps

C'est l'idée qui explique presque tout le reste. Quand tu appelles `draw`, rien n'est dessiné :

1. le CPU **enregistre** des commandes dans un `CommandBuffer` ;
2. `Queue::submit` les **envoie**, et rend la main aussitôt ;
3. le GPU les **exécute** plus tard, à son rythme.

Entre 2 et 3, ton programme continue. Trois conséquences :

- **Ne détruis pas** ce que le GPU utilise encore.
- **Ne modifie pas** un buffer ou un descriptor set qu'il est en train de lire.
- **Dis-lui dans quel ordre** faire les choses quand l'une dépend de l'autre.

Trois outils servent à cela, détaillés dans [Commandes et synchronisation](05-commandes.md) :

| Outil | Qui attend | Quoi |
| --- | --- | --- |
| `Fence` | Le CPU | La fin d'un envoi |
| `Semaphore` | Un envoi, ou la présentation | La fin d'un autre envoi, ou une image du swapchain |
| Barrière (`buffer_barrier`, `transition_image_layout`) | Des commandes | Les commandes précédentes, dans la même queue |

## Créer et détruire

Tous les objets suivent le même modèle :

```rust
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_vulkan::toolkit::context::device::Device;
use oxydoras_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_vulkan::toolkit::vk::VkBufferUsageFlags;

fn create_then_destroy(device: &Device) -> Result<(), VkError> {
    // Une description, puis `new`.
    let description = BufferDescription::new(1024, VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT);
    let buffer = Buffer::new(device, &description, MemoryAccess::CpuWrite)?;

    // `handle()` donne l'identifiant de Vulkan, utile dans un message.
    println!("{:?}", buffer.handle());

    Ok(())
} // `Drop` détruit le buffer et rend sa mémoire.
```

- **Un objet existe ou n'existe pas.** Il n'y a ni `setup`, ni `cleanup`, ni état à moitié créé.
- **Chaque objet garde ses parents en vie**, grâce à un `Arc`. Un `Buffer` peut survivre à la variable `device` : le vrai device n'est détruit qu'après lui. L'ordre de destruction est donc libre.
- **`Drop` n'attend pas le GPU.** C'est la seule précaution qui reste. Avant de laisser partir des objets encore utilisés, attends une `Fence`, ou appelle `Device::wait_idle` à la fermeture du programme.
- **Les ressources citées par un command buffer ou liées à un descriptor set ne sont pas gardées en vie.** C'est à toi de les conserver.

La plupart des descriptions ont un `Default`. N'écris alors que ce qui change :

```rust
use oxydoras_vulkan::toolkit::image::sampler::SamplerDescription;
use oxydoras_vulkan::toolkit::vk::VkFilter;

let pixelated = SamplerDescription { mag_filter: VkFilter::VK_FILTER_NEAREST, ..Default::default() };
```

## Les erreurs

Toute fonction qui peut échouer renvoie `Result<_, VkError>`. Une fonction du programme peut utiliser `?` partout. Les messages sont en français et disent ce qui manque. Voir [Erreurs et dépannage](09-erreurs.md).

## Les fautes que Rust ne voit pas

Les méthodes de toolkit sont sûres au sens de Rust pour les handles et la mémoire du CPU. Mais Vulkan a des centaines de règles d'usage, et le compilateur ne peut pas les vérifier. Il te reste à :

- attendre que le GPU ait fini avant de détruire un objet qu'il utilise ;
- ne combiner que des objets du même device ;
- donner des descriptions permises par Vulkan et par le GPU ;
- donner du SPIR-V valide.

Les **validation layers** contrôlent ces points pendant l'exécution. Active-les pendant tout le développement, avec [`DebuggerDescription`](03-demarrage.md#debuggerdescription). Un programme qui « marche » avec des messages d'erreur peut planter sur un autre GPU.

## Un seul thread

Les objets ne sont ni `Send` ni `Sync` : le compilateur refuse de les donner à un autre thread. Un seul thread parle donc à Vulkan, celui du rendu. Pour charger des fichiers en parallèle, envoie des données simples (`Vec<u8>`, `Vec<Vertex>`) d'un thread à l'autre, et crée les objets dans le thread de rendu.

## Les conventions

| Sujet | Convention |
| --- | --- |
| Coordonnées de l'écran | `x` va de -1 à gauche à 1 à droite. `y` va de **-1 en haut à 1 en bas**, à l'inverse d'OpenGL |
| Profondeur | De 0, tout près, à 1, au loin. Le plus proche l'emporte |
| Face avant | Celle dont les sommets tournent, à l'écran, dans le sens **inverse des aiguilles d'une montre**. L'autre n'est pas dessinée par défaut |
| Couleurs | Le swapchain est en sRGB si possible : le shader calcule en linéaire, et le GPU convertit. Les textures de couleur sont en `_SRGB`, les autres (normales, rugosité) en `_UNORM` |
| Tailles et décalages | En octets |
| Durées | En nanosecondes. `u64::MAX` attend sans limite |
| Noms | `VkXxx` et `VK_XXX` gardent leur nom officiel, pour les chercher dans la documentation de Vulkan |

## Le matériel requis

- Vulkan **1.3**. Le dynamic rendering et `synchronization2` sont toujours activés.
- Un système **64 bits**. Le crate refuse de compiler ailleurs.
- **Windows** pour ouvrir une fenêtre. Sans fenêtre, Linux convient aussi.
- Un compilateur C++, pour Vulkan Memory Allocator.

## Les limites actuelles

Ce que toolkit ne propose pas encore, pour ne pas le chercher :

| Absent | En attendant |
| --- | --- |
| Compute shaders | Ni pipeline, ni commandes pour eux |
| Création des mipmaps par le GPU | Les calculer sur le CPU et les envoyer niveau par niveau, voir [Copies](05-commandes.md#copies) |
| Disposition par niveau de mipmap ou par couche | `transition_image_layout` s'applique à toute l'image |
| Copie d'une image vers un buffer | Les tests chargent eux-mêmes la fonction, voir `tests/common/image.rs` |
| MSAA, stencil, images 3D | Les pipelines ont un échantillon par pixel et pas de stencil, les images sont en 2D |
| Mesure du temps du GPU | Les fonctions sont dans le binding, voir le test `008_timestamp.rs` |
| Surface sous Linux et macOS | `Surface::from_handle` accepte une surface créée autrement |
| Render passes | Volontaire : le moteur utilise le [dynamic rendering](https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/02_Graphics_pipeline_basics/03_Dynamic_rendering.html) |

## Pour aller plus loin

- [Frames in flight](https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/03_Drawing/03_Frames_in_flight.html), dans le tutoriel de Khronos : pourquoi le CPU et le GPU se chevauchent.
- L'ensemble des [liens utiles](12-liens.md).
