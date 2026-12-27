# 07. Descriptor sets

[Sommaire](README.md) · Précédent : [Shaders et pipelines](06-shaders-et-pipelines.md) · Suivant : [Fenêtre et frames](08-fenetre-et-frames.md)

Un shader ne reçoit pas ses buffers et ses textures un par un, mais par groupes : les **descriptor sets**.

| Objet | Rôle | Comparaison |
| --- | --- | --- |
| `DescriptorSetLayout` | Ce que le shader attend : numéros, types, quantités | La signature d'une fonction |
| `DescriptorPool` | Fournit les sets | La réserve |
| `DescriptorSet` | Les ressources réellement données | Les arguments |

Tous les exemples de cette page servent ce shader :

```glsl
layout(set = 0, binding = 0) uniform Material {
    vec4 tint;
};
layout(set = 0, binding = 1) uniform sampler2D color_map;
```

## DescriptorSetLayout, DescriptorPool et DescriptorSet

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::DescriptorPool;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::DescriptorResource;
use oxydoras_ext_vulkan::toolkit::image::Image;
use oxydoras_ext_vulkan::toolkit::image::sampler::Sampler;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkShaderStageFlags};

// Les numéros écrits dans le shader.
const TINT: u32 = 0;
const COLOR_MAP: u32 = 1;

/// 1. Au démarrage : ce que le shader attend. Le pipeline est créé avec ce `PipelineLayout`.
fn create_layouts(device: &Device) -> Result<(DescriptorSetLayout, PipelineLayout), VkError> {
    let fragment = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
    let set_layout = DescriptorSetLayout::new(
        device,
        &[
            VkDescriptorSetLayoutBinding::new(TINT, VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, fragment),
            VkDescriptorSetLayoutBinding::new(COLOR_MAP, VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, fragment),
        ],
    )?;
    // `set_layouts[0]` est le set numéro 0 du shader.
    let pipeline_layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout], ..Default::default() })?;
    Ok((set_layout, pipeline_layout))
}

/// 2. Au chargement : un set par matériau. Garder `tint`, `image` et `sampler` tant que le set sert.
fn create_material(pool: &DescriptorPool, layout: &DescriptorSetLayout, tint: &Buffer, image: &Image, sampler: &Sampler) -> Result<DescriptorSet, VkError> {
    let set = pool.allocate_descriptor_set(layout)?;
    set.link(TINT, tint)?;
    set.link(COLOR_MAP, &DescriptorResource::texture(image, sampler)?)?;
    Ok(set)
}

/// 3. À chaque frame, avant de dessiner les objets de ce matériau.
fn bind_material(commands: &CommandBuffer, pipeline_layout: &PipelineLayout, material: &DescriptorSet) {
    commands.bind_graphic_descriptor_sets(pipeline_layout, 0, &[material], &[]);
}
```

Le pool se crée avec `DescriptorPool::new(device, &DescriptorPoolDescription::default())`. Par défaut il contient 4096 sets, 1024 uniform buffers, 1024 storage buffers et 4096 textures, assez pour commencer.

À retenir :

- `link` prend le **numéro du shader**, pas la position dans la liste. Les numéros peuvent avoir des trous.
- `link` vérifie le numéro, le type et la taille, et renvoie une erreur précise.
- L'image doit être en `SHADER_READ_ONLY_OPTIMAL` **au moment du dessin**, pas au moment du lien.
- Un set ne garde pas ses ressources en vie.
- Ne modifie pas un set que le GPU lit. Après un `link`, réenregistre les command buffers où il était déjà lié.

Un set par matériau, un set par frame pour la caméra : range ensemble ce qui change au même rythme. Quatre sets à la fois sont garantis partout.

## Un tableau de ressources

`descriptor_count` en demande plusieurs au même numéro, et `link_array` les remplit un par un. Dans le shader : `uniform sampler2D textures[4];`.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::DescriptorResource;
use oxydoras_ext_vulkan::toolkit::image::Image;
use oxydoras_ext_vulkan::toolkit::image::sampler::Sampler;
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkShaderStageFlags};

fn textures_binding(binding: u32, count: u32) -> VkDescriptorSetLayoutBinding<'static> {
    VkDescriptorSetLayoutBinding::new(binding, VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT).descriptor_count(count)
}

fn link_textures(set: &DescriptorSet, binding: u32, images: &[Image], sampler: &Sampler) -> Result<(), VkError> {
    for (element, image) in (0..).zip(images) {
        set.link_array(binding, element, &DescriptorResource::texture(image, sampler)?)?;
    }
    Ok(())
}
```

Tous les éléments doivent être remplis avant le dessin, sauf en [bindless](#bindless).

## DescriptorSetLinkable

`link` accepte un `Buffer` entier, ou une `DescriptorResource` pour une partie de buffer ou une texture. Pour lier directement un type de ton moteur, implémente ce trait :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::{DescriptorResource, DescriptorSetLinkable};
use oxydoras_ext_vulkan::toolkit::image::Image;
use oxydoras_ext_vulkan::toolkit::image::sampler::Sampler;

struct Texture {
    image: Image,
    sampler: Sampler,
}

/// Permet d'écrire `set.link(COLOR_MAP, &texture)`.
impl DescriptorSetLinkable for Texture {
    fn descriptor_resource(&self) -> Result<DescriptorResource<'_>, VkError> {
        DescriptorResource::texture(&self.image, &self.sampler)
    }
}
```

## Un décalage au moment du dessin

Un type `…_DYNAMIC` laisse choisir la partie du buffer à chaque dessin. Un seul set et un seul buffer suffisent alors pour les paramètres de tous les objets.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::DescriptorResource;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::PipelineLayout;
use oxydoras_ext_vulkan::toolkit::vk::VkBufferUsageFlags;

/// Une teinte par objet, espacées comme le GPU le demande. Renvoie aussi cet espacement.
fn create_tints(device: &Device, tints: &[[f32; 4]]) -> Result<(Buffer, u64), VkError> {
    let alignment = device.physical_device().properties().limits.min_uniform_buffer_offset_alignment;
    let stride = (size_of::<[f32; 4]>() as u64).next_multiple_of(alignment);

    let mut buffer = Buffer::new(device, &BufferDescription::new(stride * tints.len() as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    for (index, tint) in (0..).zip(tints) {
        buffer.write_at(index * stride, tint)?;
    }
    Ok((buffer, stride))
}

/// Lie la taille d'un seul élément : lier le buffer entier interdirait tout décalage.
fn link_tints(set: &DescriptorSet, binding: u32, buffer: &Buffer) -> Result<(), VkError> {
    set.link(binding, &DescriptorResource::Buffer { buffer, offset: 0, size: size_of::<[f32; 4]>() as u64 })
}

fn draw_with_tint(commands: &CommandBuffer, layout: &PipelineLayout, set: &DescriptorSet, object: u32, stride: u64) {
    commands.bind_graphic_descriptor_sets(layout, 0, &[set], &[object * stride as u32]);
    commands.draw(3, 1, 0, 0);
}
```

Le layout déclare `VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC`, et la description du pool doit prévoir ce type, absent de ses valeurs par défaut.

## Bindless

Un seul set contient toutes les textures du moteur, et chaque objet donne le numéro de la sienne. Plus besoin de changer de set entre deux objets. Des éléments peuvent rester vides, et les textures et storage buffers peuvent changer après avoir été liés, même pendant que le GPU dessine avec les autres éléments.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorPoolSize, VkDescriptorSetLayoutBinding, VkDescriptorType, VkShaderStageFlags};

const MAX_TEXTURES: u32 = 1024;

/// Le device doit avoir été créé avec `use_bindless_descriptor`.
fn create_texture_table(device: &Device) -> Result<(DescriptorSetLayout, DescriptorSet), VkError> {
    let texture = VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
    let binding = VkDescriptorSetLayoutBinding::new(0, texture, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT).descriptor_count(MAX_TEXTURES);
    let layout = DescriptorSetLayout::bindless(device, &[binding])?;

    let pool_sizes = [VkDescriptorPoolSize { descriptor_type: texture, descriptor_count: MAX_TEXTURES }];
    let pool = DescriptorPool::new(device, &DescriptorPoolDescription { max_sets: 1, pool_sizes: &pool_sizes, update_after_bind: true })?;

    // Le set garde son pool en vie.
    let set = pool.allocate_descriptor_set(&layout)?;
    Ok((layout, set))
}
```

Dans le shader, un numéro qui varie d'un pixel à l'autre doit être entouré de `nonuniformEXT(...)`, avec `#extension GL_EXT_nonuniform_qualifier : require`.

Même en bindless, ne remplace pas un élément que le GPU est en train de lire. Remplis un élément libre, ou attends.

## Réutiliser un pool

`reset` reprend la place de tous les sets d'un coup. C'est la méthode simple pour des sets qui ne durent qu'une frame : un pool par frame en vol, vidé quand sa `Fence` est signalée.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::Buffer;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::DescriptorPool;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;

struct FrameDescriptors {
    pool: DescriptorPool,
    sets: Vec<DescriptorSet>,
}

impl FrameDescriptors {
    /// Le GPU a fini la dernière frame qui utilisait ces sets.
    fn restart(&mut self) -> Result<(), VkError> {
        self.sets.clear(); // d'abord les sets, sinon `reset` refuse
        self.pool.reset()
    }

    fn add(&mut self, layout: &DescriptorSetLayout, buffer: &Buffer) -> Result<&DescriptorSet, VkError> {
        let set = self.pool.allocate_descriptor_set(layout)?;
        set.link(0, buffer)?;
        self.sets.push(set);
        Ok(&self.sets[self.sets.len() - 1])
    }
}
```

Détruire un set ne rend pas sa place. Sans `reset`, un pool finit par être plein.

## Pour aller plus loin

- Test : [`028_descriptor_sets.rs`](../../oxydoras-ext-vulkan/tests/028_descriptor_sets.rs), qui montre tous ces cas
- Dans le tutoriel de Khronos : [les layouts](https://docs.vulkan.org/tutorial/latest/05_Uniform_buffers/00_Descriptor_set_layout_and_buffer.html), puis [les pools et les sets](https://docs.vulkan.org/tutorial/latest/05_Uniform_buffers/01_Descriptor_pool_and_sets.html)
- Vulkan : [`VkDescriptorType`](https://docs.vulkan.org/refpages/latest/refpages/source/VkDescriptorType.html), [`VkDescriptorBindingFlagBits`](https://docs.vulkan.org/refpages/latest/refpages/source/VkDescriptorBindingFlagBits.html)
