# 07. Ressources et matériaux

[Sommaire](README.md) · Précédent : [Renderer](06-renderer.md) · Suivant : [Streaming](08-streaming.md)

## But

Ranger meshes, textures et matériaux de façon à dessiner des milliers d'objets différents en changeant le moins de choses possible entre deux dessins.

## Ce qu'on a déjà

- `Buffer`, `Image`, `RawSampler`, et VMA qui partage la mémoire entre eux.
- [`DescriptorSetLayout::bindless`](../../oxydoras-vulkan/src/toolkit/descriptor_set/descriptor_set_layout.rs) et `link_array`, montrés dans le test `028`.
- [`DescriptorSetLinkable`](../../oxydoras-vulkan/src/toolkit/descriptor_set/descriptor_set_linkable.rs) : un type de core, comme une texture avec son sampler, se lie sans que toolkit le connaisse.
- `draw_indexed` avec `first_index`, `vertex_offset` et `first_instance` : de quoi mettre tous les meshes dans le même buffer.

## Les handles

Les composants et le snapshot désignent les ressources sans les contenir :

```rust
/// Désigne une ressource sans la posséder : 8 octets, `Copy` et `Send`, donc rangeable dans un composant et dans le snapshot.
pub struct Handle<T> {
    index: u32,
    /// Change quand la place est réutilisée : un vieux handle ne désigne plus rien, au lieu de désigner autre chose.
    generation: u32,
    kind: PhantomData<fn() -> T>,
}

pub enum Slot<T> {
    /// Demandée, pas encore prête : le rendu met un substitut à la place, ou ne dessine pas l'objet.
    Loading,
    Ready(T),
    Failed,
}
```

La table qui associe un handle à son contenu existe **en deux exemplaires**, de chaque côté de la frontière :

| Table | Contient | Appartient à |
| --- | --- | --- |
| Côté CPU (`asset/`) | Chemin, état du chargement, volume englobant | la simulation |
| Côté GPU (`render/`) | `MeshRange`, `Image`, place dans le tableau bindless | le renderer |

Le crate `slotmap` fournit déjà des clés avec génération. L'écrire soi-même tient en une centaine de lignes, et c'est un bon exercice.

**Quand libérer ?** Deux possibilités :

1. **Par scène** : tout ce qui a été chargé pour une scène part avec elle. Simple, prévisible, suffisant longtemps. C'est mon conseil.
2. **Par comptage** : un `Arc` dans chaque handle. Plus fin, mais le handle n'est plus `Copy`, et une ressource peut disparaître puis revenir à chaque frame.

## La géométrie partagée

Un gros buffer de sommets et un gros buffer d'indices pour tous les meshes. Chaque mesh y occupe une plage :

```rust
/// Où se trouve un mesh dans les deux gros buffers de sommets et d'indices.
#[derive(Debug, Clone, Copy)]
pub struct MeshRange {
    pub first_index: u32,
    pub index_count: u32,
    pub vertex_offset: i32,
}

impl MeshRange {
    /// `object` : l'index de l'objet dans le storage buffer, que le shader lit dans `gl_InstanceIndex`.
    pub fn draw(&self, object: u32) -> VkDrawIndexedIndirectCommand {
        VkDrawIndexedIndirectCommand {
            index_count: self.index_count,
            instance_count: 1,
            first_index: self.first_index,
            vertex_offset: self.vertex_offset,
            first_instance: object,
        }
    }
}
```

- `bind_vertex_buffers` et `bind_index_buffer` une seule fois par passe.
- C'est la condition du dessin indirect : une commande indirecte ne peut pas changer de buffer.

**Le format des sommets.** Un seul au départ : position, normale, coordonnées de texture, soit 32 octets. La tangente (16 octets) vient avec les normal maps, et les poids du squelette vont dans **un second buffer**, réservé aux meshes animés. Compresser les sommets est une optimisation classique, à garder pour plus tard.

**Des indices en `u32` partout.** Mélanger `u16` et `u32` oblige à changer de buffer entre deux dessins.

**Gérer les plages.** Il faut un petit allocateur qui prend et rend des morceaux :

- pour commencer, avancer sans jamais rien rendre, et vider le tout au changement de scène ;
- ensuite, le crate `offset-allocator`, ou les « blocs virtuels » de VMA (`vmaCreateVirtualBlock`). VMA est déjà là : il ne manque que leur déclaration dans `oxydoras-ext-vma`.

Une plage rendue passe par la file de destruction de la [fiche 06](06-renderer.md#la-destruction-différée) avant d'être réutilisée.

## Les descriptor sets

Deux sets, et un seul `PipelineLayout` pour toute la scène :

| Set | Contenu | Change | Créé avec |
| --- | --- | --- | --- |
| 0, un par frame en vol | Caméra, objets, matériaux, os, lumières | À chaque frame, après la fence | `DescriptorSetLayout::new` |
| 1, unique | Toutes les textures, dans un tableau | Quand une texture arrive | `DescriptorSetLayout::bindless` |

Un matériau devient alors **une ligne dans un storage buffer**, avec des index de textures :

```rust
/// Un objet à dessiner, dans un storage buffer. Même disposition que `ObjectData` dans `mesh.vert`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct ObjectData {
    pub world_from_model: Mat4,
    /// L'inverse transposée : les normales restent perpendiculaires même avec une échelle différente par axe.
    pub normal_matrix: Mat4,
    pub material: u32,
    pub first_joint: u32,
    pub padding: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MaterialData {
    pub base_color: Vec4,
    /// xyz : la couleur du reflet. w : sa brillance.
    pub specular: Vec4,
    /// Des index dans le tableau bindless de textures.
    pub base_color_texture: u32,
    pub normal_texture: u32,
    pub padding: [u32; 2],
}
```

Dessiner un objet avec un autre matériau ne demande plus aucun changement d'état. Le shader fait la recherche lui-même :

```glsl
#version 460

struct ObjectData {
    mat4 world_from_model;
    mat4 normal_matrix;
    uint material;
    uint first_joint;
    uint padding[2];
};

layout(set = 0, binding = 0) uniform Camera { mat4 clip_from_world; vec4 position; } camera;
layout(set = 0, binding = 1, std430) readonly buffer Objects { ObjectData objects[]; };

layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec2 uv;

layout(location = 0) out vec3 world_position;
layout(location = 1) out vec3 world_normal;
layout(location = 2) out vec2 out_uv;
layout(location = 3) flat out uint material;

void main() {
    // Dans Vulkan, gl_InstanceIndex commence à first_instance : c'est le numéro de l'objet.
    ObjectData object = objects[gl_InstanceIndex];
    vec4 world = object.world_from_model * vec4(position, 1.0);

    world_position = world.xyz;
    world_normal = mat3(object.normal_matrix) * normal;
    out_uv = uv;
    material = object.material;
    gl_Position = camera.clip_from_world * world;
}
```

**Les places réservées du tableau de textures.** Les premières servent de valeurs par défaut : 0 pour le blanc, 1 pour une normale plate, 2 pour le damier d'erreur. Le shader n'a ainsi aucun `if` : un matériau sans texture lit du blanc.

### Un ajout à prévoir dans toolkit

`bindless` autorise les changements entre l'enregistrement et l'envoi (`UPDATE_AFTER_BIND`). Le streaming, lui, écrit une nouvelle place **pendant que le GPU exécute la frame précédente**, qui lit d'autres places du même set. Le drapeau prévu exactement pour cela est `VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT`. Il est dans le binding, avec son option du GPU `descriptor_binding_update_unused_while_pending`, mais ni `Device` ni `bindless` ne l'activent. L'ajouter en début de J4.

Même avec lui, une place **encore lue** ne doit pas être réécrite. Quand une texture part, sa place passe elle aussi par la file de destruction.

## Les pipelines

Un pipeline par **façon de dessiner**, pas par matériau : opaque, opaque à deux faces, transparent, animé. Une dizaine au plus.

- Les créer tous au démarrage. En créer un pendant une frame fait une saccade.
- Une table de `PipelineKey` vers `Pipeline`, où la clé réunit ce qui change : transparence, faces, squelette.
- Dans le snapshot, trier les objets par clé pour changer de pipeline le moins souvent possible.

## Les shaders

`Pipeline` lit ses `.spv` par chemin. Pour les exemples, c'est parfait. Pour un programme distribué, le chemin n'existe plus sur l'autre PC. Mon conseil :

1. **Maintenant** : garder les `.spv` dans le dépôt, à côté des sources, comme aujourd'hui.
2. **Ensuite** : que `Pipeline` accepte aussi des octets, avec `include_bytes!` pour les shaders du moteur.
3. **Confort** : en debug, surveiller les fichiers et recréer le pipeline quand un `.spv` change. Avec la file de destruction, le remplacement est sans risque. C'est l'outil qui fait gagner le plus de temps en écrivant l'éclairage.

Côté langage, rester en GLSL. Slang est intéressant, mais ce serait une nouveauté de plus à apprendre en même temps.

## Pièges

- **L'alignement entre Rust et GLSL.** Un `vec3` occupe 16 octets dans un tableau `std430`, contre 12 pour un `Vec3` en Rust. N'utiliser que des `vec4`, des `mat4` et des entiers groupés par quatre. Un `assert!(size_of::<ObjectData>() == 144)` constant attrape le reste.
- **`nonuniformEXT`** autour de l'index de texture, dès que des matériaux différents se mélangent dans un même dessin. Sans lui, l'image est juste sur certains GPU et fausse sur d'autres. L'option correspondante est déjà activée par `use_bindless_descriptor`.
- **Couleur ou donnée ?** Une texture de couleur se lit en `_SRGB`, une normal map ou une rugosité en `_UNORM`. Se tromper donne une image un peu fausse, difficile à diagnostiquer. Le mettre dans le type de la demande de chargement.
- **La taille du tableau bindless** se fixe à la création. 4096 textures conviennent à un PC, à vérifier contre les limites du GPU.

## Fini quand

- **Tests** : un vieux handle ne donne rien après réutilisation, deux meshes dans le même buffer se dessinent au bon endroit, une texture absente donne le damier.
- **Exemple `005`** : plusieurs meshes, plusieurs textures, un seul `bind_graphic_descriptor_sets` par frame.
