# 04. Mémoire et ressources

[Sommaire](README.md) · Précédent : [Démarrage](03-demarrage.md) · Suivant : [Commandes et synchronisation](05-commandes.md)

Le GPU lit deux sortes de ressources : des **buffers**, de simples suites d'octets, et des **images**, qu'il range à sa façon pour les lire vite.

## Choisir la mémoire

Le seul choix à faire est `MemoryAccess` : qui accède à la ressource ?

| Valeur | Qui | Pour |
| --- | --- | --- |
| `Gpu` | Le GPU seulement. C'est la mémoire la plus rapide pour lui | Textures, meshes, images où dessiner |
| `CpuWrite` | Le CPU écrit, dans l'ordre et sans relire | Ce qui change à chaque frame, et les buffers de transfert |
| `CpuRead` | Le CPU lit | Récupérer un résultat du GPU |

Vulkan Memory Allocator ([VMA](https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator)) en déduit le type de mémoire. Il réserve de gros blocs et les partage entre les ressources : tu peux créer des milliers de buffers sans atteindre la limite d'allocations de Vulkan.

Pour remplir une ressource `Gpu`, le CPU écrit dans un buffer `CpuWrite`, appelé *staging buffer*, puis le GPU copie. Voir [Remplir un buffer réservé au GPU](#remplir-un-buffer-réservé-au-gpu).

## Buffer

Un buffer et sa mémoire. La description dit sa taille, en octets, et ses usages : un usage oublié est une faute, signalée par les validation layers.

| Usage | Pour |
| --- | --- |
| `VERTEX_BUFFER`, `INDEX_BUFFER` | Les sommets, les indices |
| `UNIFORM_BUFFER` | De petits paramètres de shader : caméra, matériau |
| `STORAGE_BUFFER` | De grands tableaux lus par un shader |
| `INDIRECT_BUFFER` | Les paramètres d'un [dessin indirect](06-shaders-et-pipelines.md#dessin-indirect) |
| `TRANSFER_SRC`, `TRANSFER_DST` | La source, la destination d'une copie |

### Remplir un buffer depuis le CPU

`map` rend le buffer accessible, puis `write` y copie des données. `map_and_write` enchaîne les deux. Un seul `map` suffit pour toute la vie du buffer : pour les écritures suivantes, `write` suffit.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::VkBufferUsageFlags;

/// `T` est un type simple, en `#[repr(C)]` et sans octets de remplissage si un shader le lit.
fn create_filled_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, content: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &BufferDescription::new(size_of_val(content) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map_and_write(content)?;
    Ok(buffer)
}
```

- `write_at(offset, &données)` écrit à partir de `offset`, en octets. Une écriture qui déborde renvoie `BufferWriteOutOfBounds`, sans rien écrire.
- `write` ne sait pas si le GPU lit encore le buffer. Pour des données qui changent à chaque frame, prévois un buffer par frame en vol.
- La disposition des champs dans un shader (`std140`, `std430`) n'est pas toujours celle de Rust. Un `vec3` occupe souvent 16 octets : préfère `[f32; 4]`.

### Lire un résultat

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::VkBufferUsageFlags;

fn create_readback_buffer(device: &Device, size: u64) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &BufferDescription::new(size, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
    buffer.map()?;
    Ok(buffer)
}

/// Le GPU a fini d'écrire : attendre la fence de l'envoi avant d'appeler cette fonction.
fn read_floats(buffer: &Buffer) -> Result<Vec<f32>, VkError> {
    let bytes = buffer.read()?;
    Ok(bytes.as_chunks::<4>().0.iter().map(|bytes| f32::from_ne_bytes(*bytes)).collect())
}
```

Après la copie, il faut aussi une barrière vers le CPU : voir [`buffer_barrier`](05-commandes.md#buffer_barrier).

### Remplir un buffer réservé au GPU

Pour un mesh, chargé une fois et lu à chaque frame :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkAccessFlags, VkBufferCopy, VkBufferUsageFlags, VkPipelineStageFlags};

/// Renvoie le vertex buffer, et le buffer de transfert à garder jusqu'à ce que le GPU ait fini la copie.
fn upload_vertices<T: Copy>(device: &Device, commands: &CommandBuffer, vertices: &[T]) -> Result<(Buffer, Buffer), VkError> {
    let size = size_of_val(vertices) as u64;

    let mut staging = Buffer::new(device, &BufferDescription::new(size, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::CpuWrite)?;
    staging.map_and_write(vertices)?;

    let usage = VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT;
    let buffer = Buffer::new(device, &BufferDescription::new(size, usage), MemoryAccess::Gpu)?;

    commands.transfer_buffer_to_buffer(&staging, &buffer, &VkBufferCopy::full(size))?;
    // Les dessins qui suivent attendent la fin de la copie.
    let copy = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
    let vertex_read = (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT);
    commands.buffer_barrier(&buffer, copy, vertex_read);

    Ok((buffer, staging))
}
```

## Image

Une image en 2D, sa mémoire, et une vue sur tout son contenu. Elle peut avoir plusieurs niveaux de mipmap et plusieurs couches.

### Une image où dessiner

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkExtent2D, VkExtent3D, VkFormat, VkImageUsageFlags};

/// Une image de couleur, qu'un shader pourra lire ensuite.
fn create_color_target(device: &Device, size: VkExtent2D) -> Result<Image, VkError> {
    let description = ImageDescription {
        format: VkFormat::VK_FORMAT_R16G16B16A16_SFLOAT,
        extent: VkExtent3D::from(size),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
        ..Default::default()
    };
    Image::new(device, &description, MemoryAccess::Gpu)
}

/// L'image de profondeur, à la taille de l'image de couleur.
fn create_depth_target(device: &Device, size: VkExtent2D) -> Result<Image, VkError> {
    let description = ImageDescription {
        format: VkFormat::VK_FORMAT_D32_SFLOAT,
        extent: VkExtent3D::from(size),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT,
        ..Default::default()
    };
    Image::new(device, &description, MemoryAccess::Gpu)
}
```

### Une texture

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkBufferUsageFlags, VkExtent3D, VkFormat, VkImageLayout, VkImageUsageFlags};

/// `pixels` : 4 octets par pixel, ligne par ligne depuis le haut. Garder le buffer renvoyé jusqu'à la fin de la copie.
fn upload_texture(device: &Device, commands: &CommandBuffer, width: u32, height: u32, pixels: &[u8]) -> Result<(Image, Buffer), VkError> {
    let mut staging = Buffer::new(device, &BufferDescription::new(pixels.len() as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::CpuWrite)?;
    staging.map_and_write(pixels)?;

    let description = ImageDescription {
        format: VkFormat::VK_FORMAT_R8G8B8A8_SRGB,
        extent: VkExtent3D::new(width, height, 1),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT,
        ..Default::default()
    };
    let image = Image::new(device, &description, MemoryAccess::Gpu)?;

    // Recevoir la copie, puis être lue par les shaders.
    commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);
    commands.transfer_buffer_to_image(&staging, &image)?;
    commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);

    Ok((image, staging))
}
```

Pour envoyer une grande image en plusieurs fois, ou remplir ses mipmaps, voir [`BufferImageRegion`](05-commandes.md#une-image-morceau-par-morceau).

Tous les formats ne conviennent pas à tous les usages sur tous les GPU. Ceux des exemples de cette page sont pris en charge par les PC courants. La [base de Vulkan](https://vulkan.gpuinfo.org/) donne le détail.

## ImageView

Une vue dit quelle partie d'une image utiliser. `Image` en crée une sur tout son contenu, donnée par `image_view()`. Elle suffit presque toujours.

Une image réservée aux copies n'a pas de vue, car Vulkan l'interdit : `image_view()` renvoie alors `ImageNoDefaultView`.

`create_view` en ajoute d'autres. Par défaut, une image à plusieurs couches est vue comme un tableau. Une cubemap a donc besoin de sa propre vue :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription, ImageView, ImageViewDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkExtent3D, VkFormat, VkImageAspectFlags, VkImageCreateFlags, VkImageSubresourceRange, VkImageUsageFlags, VkImageViewType};

/// Six couches, une par face, dans l'ordre +X, -X, +Y, -Y, +Z, -Z.
fn create_cubemap(device: &Device, side: u32) -> Result<(Image, ImageView), VkError> {
    let description = ImageDescription {
        format: VkFormat::VK_FORMAT_R8G8B8A8_SRGB,
        extent: VkExtent3D::new(side, side, 1),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT,
        layers: 6,
        create_flags: VkImageCreateFlags::VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT,
        ..Default::default()
    };
    let image = Image::new(device, &description, MemoryAccess::Gpu)?;

    let range = VkImageSubresourceRange { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 6, level_count: 1, ..Default::default() };
    let view = image.create_view(&ImageViewDescription { view_type: VkImageViewType::VK_IMAGE_VIEW_TYPE_CUBE, image_subresource_range: range })?;
    Ok((image, view))
}
```

Une vue garde son image en vie.

## Sampler

La façon dont un shader lit une texture : filtrage, répétition, mipmaps. Il n'est lié à aucune image : quelques samplers suffisent pour tout un moteur.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::image::sampler::{Sampler, SamplerDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkFilter, VkSamplerAddressMode};

/// Pour les textures des objets. Le device doit avoir été créé avec `use_sampler_anisotropy`.
fn create_smooth_sampler(device: &Device) -> Result<Sampler, VkError> {
    let limit = device.physical_device().properties().limits.max_sampler_anisotropy;
    Sampler::new(device, &SamplerDescription { max_anisotropy: Some(limit.min(8.0)), ..Default::default() })
}

/// Pour une interface ou du pixel art : pixels nets, sans répétition.
fn create_pixel_sampler(device: &Device) -> Result<Sampler, VkError> {
    let clamp = VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    let description = SamplerDescription {
        mag_filter: VkFilter::VK_FILTER_NEAREST,
        min_filter: VkFilter::VK_FILTER_NEAREST,
        address_mode_u: clamp,
        address_mode_v: clamp,
        ..Default::default()
    };
    Sampler::new(device, &description)
}
```

Par défaut : filtrage linéaire, texture répétée, tous les niveaux de mipmap, sans anisotropie. `compare_op` sert aux ombres.

## MemoryBudget

La mémoire utilisée et disponible, une entrée par mémoire du GPU. De quoi l'afficher, ou ralentir un chargement.

```rust
use oxydoras_ext_vulkan::toolkit::context::device::Device;

fn print_memory(device: &Device) {
    for (index, memory) in device.memory_budgets().iter().enumerate() {
        let mebibytes = |bytes: u64| bytes / (1024 * 1024);
        println!("mémoire {index} : {} Mio sur {}, {} ressources", mebibytes(memory.usage), mebibytes(memory.budget), memory.statistics.allocation_count);
    }
}
```

Avec l'extension `EXT_MEMORY_BUDGET_NAME`, les chiffres viennent du pilote. Sans elle, ce sont des estimations. Une fois par frame suffit.

## Pour aller plus loin

- Tests : [`018_memory.rs`](../../oxydoras-ext-vulkan/tests/018_memory.rs), [`024_copies.rs`](../../oxydoras-ext-vulkan/tests/024_copies.rs)
- [Staging buffer](https://docs.vulkan.org/tutorial/latest/04_Vertex_buffers/02_Staging_buffer.html), dans le tutoriel de Khronos
- Vulkan : [`VkBufferUsageFlagBits`](https://docs.vulkan.org/refpages/latest/refpages/source/VkBufferUsageFlagBits.html), [`VkImageUsageFlagBits`](https://docs.vulkan.org/refpages/latest/refpages/source/VkImageUsageFlagBits.html), [`VkSamplerCreateInfo`](https://docs.vulkan.org/refpages/latest/refpages/source/VkSamplerCreateInfo.html)
