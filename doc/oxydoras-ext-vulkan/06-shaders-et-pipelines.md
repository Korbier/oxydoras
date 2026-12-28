# 06. Shaders et pipelines

[Sommaire](README.md) · Précédent : [Commandes et synchronisation](05-commandes.md) · Suivant : [Descriptor sets](07-descriptor-sets.md)

Un **pipeline** réunit les shaders et les réglages d'une façon de dessiner. Il ne change plus ensuite : un moteur en crée donc plusieurs, un pour les objets opaques, un pour les transparents, etc.

## Les shaders

Vulkan ne lit pas le GLSL, mais du **SPIR-V**, un format déjà compilé. `glslangValidator`, fourni par le [SDK Vulkan](https://vulkan.lunarg.com/), fait la conversion :

```sh
glslangValidator -V triangle.vert -o triangle.vert.spv
```

Voici les deux shaders des exemples de cette page. Le vertex shader place chaque sommet :

```glsl
#version 450

layout(location = 0) in vec2 position;
layout(location = 1) in vec3 color;

layout(location = 0) out vec3 interpolated_color;

void main() {
    gl_Position = vec4(position, 0.0, 1.0);
    interpolated_color = color;
}
```

Le fragment shader donne la couleur de chaque pixel :

```glsl
#version 450

layout(location = 0) in vec3 interpolated_color;

layout(location = 0) out vec4 pixel;

void main() {
    pixel = vec4(interpolated_color, 1.0);
}
```

Le point d'entrée s'appelle toujours `main`.

## ShaderModule

Un shader chargé depuis un fichier SPIR-V. **Tu en as rarement besoin** : `Pipeline::new` prend directement les chemins des fichiers, ou le contenu de fichiers inclus dans le programme (`embedded_shaders`). Il sert par exemple à vérifier un fichier.

```rust
use std::path::Path;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::pipeline::shader_module::ShaderModule;
use oxydoras_ext_vulkan::toolkit::vk::VkShaderStageFlags;

fn check_vertex_shader(device: &Device, path: &Path) -> Result<(), VkError> {
    match ShaderModule::new(device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, path) {
        Ok(_) => Ok(()),
        Err(VkError::ShaderModuleInvalidSpirv) => {
            eprintln!("{} n'est pas compilé : c'est sans doute du GLSL", path.display());
            Err(VkError::ShaderModuleInvalidSpirv)
        }
        Err(error) => Err(error),
    }
}
```

Seul l'en-tête est vérifié. Un fichier abîmé plus loin peut faire planter le pilote.

## PipelineLayout

Ce que les shaders reçoivent en plus des sommets : des [descriptor sets](07-descriptor-sets.md) et des push constants. Plusieurs pipelines peuvent partager le même.

Pour des shaders qui ne reçoivent rien, `PipelineLayoutDescription::default()` suffit.

### Push constants

Quelques valeurs écrites directement dans le command buffer : le moyen le plus rapide de donner un petit paramètre par objet. 128 octets sont garantis sur tous les GPU, soit deux matrices 4x4.

```glsl
layout(push_constant) uniform Parameters {
    mat4 model;
    vec4 tint;
};
```

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkPushConstantRange, VkShaderStageFlags};

/// La même disposition que `Parameters` dans le shader.
#[repr(C)]
#[derive(Clone, Copy)]
struct Parameters {
    model: [[f32; 4]; 4],
    tint: [f32; 4],
}

const STAGE: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;

fn create_layout(device: &Device) -> Result<PipelineLayout, VkError> {
    let range = VkPushConstantRange { stage_flags: STAGE, offset: 0, size: size_of::<Parameters>() as u32 };
    PipelineLayout::new(device, &PipelineLayoutDescription { push_constant_ranges: &[range], ..Default::default() })
}

/// Entre `begin_rendering` et `end_rendering`, avant chaque dessin.
fn draw_object(commands: &CommandBuffer, layout: &PipelineLayout, parameters: Parameters, index_count: u32) {
    commands.push_constants(layout, STAGE, 0, &[parameters]);
    commands.draw_indexed(index_count, 1, 0, 0, 0);
}
```

L'étape donnée à `push_constants` est celle de la plage déclarée dans le layout.

## Pipeline

```rust
use std::mem::offset_of;
use std::path::Path;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::PipelineLayout;
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkFormat, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 2],
    color: [f32; 3],
}

/// `shaders` : le dossier des fichiers `.spv`. `color_format` : celui de l'image où dessiner.
fn create_opaque_pipeline(device: &Device, layout: &PipelineLayout, shaders: &Path, color_format: VkFormat) -> Result<Pipeline, VkError> {
    let description = PipelineDescription {
        shaders: &[
            (&shaders.join("triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
            (&shaders.join("triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
        ],
        // Le buffer numéro 0 contient des `Vertex` à la suite.
        vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
        // `new(binding, location, format, décalage)` : `location` est le numéro écrit dans le shader.
        vertex_input_attribute_description: &[
            VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, offset_of!(Vertex, position) as u32),
            VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset_of!(Vertex, color) as u32),
        ],
        // Les formats des images données à `begin_rendering`.
        rendering_color_attachment_formats: &[color_format],
        rendering_depth_attachment_format: VkFormat::VK_FORMAT_D32_SFLOAT,
        ..Default::default()
    };
    Pipeline::new(device, layout, &description)
}
```

À retenir :

- `Pipeline::new` compile les shaders, et peut prendre plusieurs millisecondes. Crée les pipelines au chargement, pas pendant une frame.
- **Les formats doivent être ceux des images où tu dessines**, profondeur comprise. Sans image de profondeur, laisse `rendering_depth_attachment_format` à sa valeur par défaut, et le test de profondeur est désactivé.
- **La profondeur est inversée** : 1 tout près, 0 au plus loin, pour rester précise à grande distance. La matrice de projection doit suivre cette règle, et `VkRenderingAttachmentInfo::depth` efface donc à 0.
- Les chemins sont lus au moment de l'appel. Un programme distribué doit donc venir avec ses fichiers `.spv`.
- Le viewport et le scissor sont donnés par le command buffer, avec `set_viewport_and_scissor`. Le pipeline survit ainsi à un changement de taille de la fenêtre.

### Les réglages

| Champ | Par défaut | À changer pour |
| --- | --- | --- |
| `cull_mode` | La face arrière n'est pas dessinée | Des objets visibles des deux côtés : `VkCullModeFlags::empty()` |
| `color_blend_attachment_states` | Vide : la couleur remplace celle d'avant | La transparence |
| `depth_write_enable` | `true` | Des objets transparents, qui respectent la profondeur sans la changer |
| `dynamic_states` | Viewport et scissor | Un viewport fixe : liste vide, et `extent`. Ou, en plus des deux premiers, `VK_DYNAMIC_STATE_CULL_MODE` et `VK_DYNAMIC_STATE_FRONT_FACE` |

Avec ces deux derniers, le pipeline ignore son `cull_mode` : le command buffer choisit les faces avant chaque dessin, par `set_cull_mode` et `set_front_face`. Un seul pipeline sert ainsi aux objets ordinaires, à deux faces et en miroir.

Pour des objets transparents, dessinés après les opaques et du plus loin au plus proche :

```rust
use oxydoras_ext_vulkan::toolkit::pipeline::PipelineDescription;
use oxydoras_ext_vulkan::toolkit::vk::VkPipelineColorBlendAttachmentState;

/// La même description, avec la transparence. `blend_states` a un élément par format de couleur.
fn transparent<'a>(opaque: &PipelineDescription<'a>, blend_states: &'a [VkPipelineColorBlendAttachmentState]) -> PipelineDescription<'a> {
    PipelineDescription { color_blend_attachment_states: blend_states, depth_write_enable: false, ..*opaque }
}

let blend_states = [VkPipelineColorBlendAttachmentState::with_blending()];
let description = transparent(&PipelineDescription::default(), &blend_states);
```

Il manque un élément ou il y en a un de trop ? `new` renvoie `PipelineBlendStatesMismatch`.

## Dessin indirect

`draw_indexed_indirect` lit les paramètres des dessins dans un buffer. Une seule commande peut ainsi dessiner toute une scène.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::vk::{VkBufferUsageFlags, VkDrawIndexedIndirectCommand};

/// Un mesh rangé dans des buffers partagés.
struct Mesh {
    index_count: u32,
    first_index: u32,
    vertex_offset: i32,
}

fn create_draws(device: &Device, meshes: &[Mesh]) -> Result<Buffer, VkError> {
    let draws: Vec<_> = (0..)
        .zip(meshes)
        .map(|(object, mesh)| VkDrawIndexedIndirectCommand {
            index_count: mesh.index_count,
            instance_count: 1,
            first_index: mesh.first_index,
            vertex_offset: mesh.vertex_offset,
            first_instance: object, // `gl_InstanceIndex` dans le shader : le numéro de l'objet
        })
        .collect();

    let mut buffer = Buffer::new(device, &BufferDescription::new(size_of_val(&draws[..]) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT), MemoryAccess::CpuWrite)?;
    buffer.map_and_write(&draws)?;
    Ok(buffer)
}

/// Le pipeline, les sommets et les indices sont déjà choisis.
fn draw_all(commands: &CommandBuffer, draws: &Buffer, count: u32) {
    commands.draw_indexed_indirect(draws, 0, count, size_of::<VkDrawIndexedIndirectCommand>() as u32);
}
```

Le device doit avoir été créé avec `use_multi_draw_indirect` pour plusieurs dessins à la fois, et avec `use_draw_indirect_first_instance` pour un `first_instance` non nul. Pour s'en passer sur un GPU qui ne les propose pas, demander `prefer_draw_indirect`, puis regarder `Device::can_draw_indirect`.

## Pour aller plus loin

- Tests : [`026_indirect_draw.rs`](../../oxydoras-ext-vulkan/tests/026_indirect_draw.rs), [`027_pipeline.rs`](../../oxydoras-ext-vulkan/tests/027_pipeline.rs)
- [Dynamic rendering](https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/02_Graphics_pipeline_basics/03_Dynamic_rendering.html), dans le tutoriel de Khronos
- Vulkan : [`VkGraphicsPipelineCreateInfo`](https://docs.vulkan.org/refpages/latest/refpages/source/VkGraphicsPipelineCreateInfo.html), [`VkPushConstantRange`](https://docs.vulkan.org/refpages/latest/refpages/source/VkPushConstantRange.html), [`VkDrawIndexedIndirectCommand`](https://docs.vulkan.org/refpages/latest/refpages/source/VkDrawIndexedIndirectCommand.html)
