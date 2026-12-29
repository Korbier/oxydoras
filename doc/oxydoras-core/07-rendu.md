# 07. Rendu

[Sommaire](README.md) · Précédent : [Ressources](06-ressources.md) · Suivant : [Render graph](08-render-graph.md)

Cette page parle à Vulkan, par la couche `toolkit`. Si un nom t'est inconnu, cherche-le dans la [documentation d'`oxydoras-ext-vulkan`](../oxydoras-ext-vulkan/README.md#trouver-un-objet).

## Renderer

Un trait à une seule fonction, `render`, appelée à chaque frame. Le moteur a déjà demandé une image à la fenêtre et ouvert le command buffer. Après `render`, il ferme, envoie et présente.

| Le moteur s'occupe de | Il te reste |
| --- | --- |
| La fenêtre, le swapchain et les changements de taille | Les pipelines et les shaders |
| Les fences, les sémaphores, les frames en vol | Les descriptor sets, un par frame en vol |
| L'image de profondeur | L'ordre des passes |
| Attendre le GPU avant de détruire le `Renderer` | Ne pas détruire en cours de jeu ce qu'une frame précédente lit encore |

Le `Renderer` se crée avec un `RenderContext`, qui donne le `device`, les formats de la fenêtre et de la profondeur, et `frames_in_flight`. Ensuite, chaque frame reçoit un `RenderFrame` :

| Champ | Sert à |
| --- | --- |
| `view` | La [`SceneView`](05-scene.md#sceneview) à dessiner |
| `commands` | Le command buffer, déjà ouvert |
| `image`, `depth`, `size` | L'image de la fenêtre, la profondeur, et leur taille. Le [render graph](08-render-graph.md) s'en sert pour toi |
| `arena` | Envoyer des données pour cette frame seulement |
| `staging` | Copier des données qui resteront sur le GPU |
| `stats` | Ajouter des [mesures de temps](10-debogage.md#les-mesures-de-temps) |
| `index` | L'exemplaire à utiliser, de 0 à `frames_in_flight - 1` |

## Un Renderer habituel

Il possède les ressources, que toutes les passes se partagent, et un render graph. À chaque frame, il met les ressources à jour, puis exécute le graphe :

```rust
use oxydoras_core::rendering::asset::AssetUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer};

/// Ce que les passes se partagent.
struct Resources {
    meshes: GpuMeshes,
    textures: GpuTextures,
    materials: GpuMaterials,
}

struct GameRenderer {
    resources: Resources,
    graph: RenderGraph<Resources>,
}

impl GameRenderer {
    fn new(context: &RenderContext, updates: AssetUpdates) -> Result<Self, GameError> {
        let resources = Resources {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
        };
        let graph = RenderGraph::new(context);
        // ... ici, les `graph.add_pass(...)?`
        Ok(Self { resources, graph })
    }
}

impl Renderer for GameRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        // Avant tout dessin, et les textures avant les matériaux, qui les citent.
        self.resources.meshes.update(frame)?;
        self.resources.textures.update(frame)?;
        self.resources.materials.update(frame, &self.resources.textures)?;
        self.graph.execute(frame, &self.resources)
    }
}
```

La passe qui dessine la scène est à copier dans ton jeu. Celle de l'exemple [`1033_first_game`](../../oxydoras-example/examples/1033_first_game/scene_pass.rs) fait tout ce que décrit cette page : seuls les deux chemins de ses shaders sont à changer. Celle du [casse-briques](../../oxydoras-alpha/src/rendering/scene_pass.rs), sans lumières ni transparence, est plus courte à lire. La suite de cette page explique de quoi elle est faite.

## FrameArena

Pour ce qui change à chaque frame : la caméra, la place des objets, les lumières. `push` copie les valeurs et dit où elles sont. Rien à créer, rien à libérer.

```rust
use bytemuck::NoUninit;
use oxydoras_core::error::GameError;
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::RenderFrame;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;

/// En GLSL, un `vec3` commence à un multiple de 16 octets : `padding` remplit le vide.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Lamp {
    position: Vec3,
    padding: f32,
    light: Vec3,
    padding_2: f32,
}

/// `frame_sets` contient un descriptor set par frame en vol.
fn send(frame: &RenderFrame, frame_sets: &[DescriptorSet], lamps: &[Lamp]) -> Result<(), GameError> {
    let clip_from_world = frame.view.cameras.main().clip_from_world(frame.aspect_ratio());
    let frame_set = &frame_sets[frame.index];
    frame_set.link(0, &frame.arena.push(&[clip_from_world])?)?;
    frame_set.link(1, &frame.arena.push(lamps)?)?;
    Ok(())
}
```

- **Un seul `push` pour ce qui va ensemble.** Mille matrices en un appel se suivent ; en mille appels, chacune occupe au moins 256 octets.
- `NoUninit` refuse à la compilation un type qui contiendrait des trous. C'est lui qui rappelle d'ajouter `padding`.

## Staging

Pour ce qui reste sur le GPU. `GpuMeshes`, `GpuTextures` et `GpuMaterials` s'en servent tout seuls. Tu n'en as besoin que pour remplir un buffer à toi : la référence de `Staging` donne un exemple. Pour un gros envoi, `remaining()` dit ce qui reste du [budget de la frame](06-ressources.md#le-chargement).

## GpuMeshes

Tous les meshes sont dans deux grands buffers, un pour les sommets et un pour les indices. Un troisième ne sert qu'aux [personnages](#la-peau-des-personnages). Les lier une seule fois suffit pour dessiner n'importe quel mesh.

`draw` dessine un objet par mesh de la liste. Si le GPU le permet, **une seule commande** dessine le tout : c'est le dessin indirect. Le shader retrouve l'objet par son numéro, `gl_InstanceIndex` :

```glsl
struct Object {
    mat4 world_from_object;
    uint material;
};

layout(std430, set = 0, binding = 1) readonly buffer Objects {
    Object objects[];
};

void main() {
    Object object = objects[gl_InstanceIndex];
    // ...
}
```

La liste des objets envoyée au shader et celle donnée à `draw` doivent donc être **dans le même ordre**. Trie-les par mesh : ceux qui partagent le même se dessinent ensemble.

Pour des objets avec un matériau, préfère `draw_objects` : il laisse de côté ceux qui attendent encore une texture. `draw` ne connaît que les meshes, et montrerait ces objets en blanc.

## La peau des personnages

Un [personnage](13-modeles.md#les-personnages) a des os qui bougent à chaque image. Le vertex shader place chaque sommet d'après les siens : c'est le *skinning*. Trois choses arrivent au shader :

| Quoi | D'où | Quand |
| --- | --- | --- |
| Les matrices des os de tous les personnages, bout à bout | `frame.view.joint_matrices`, avec `frame.arena.push` | À chaque frame |
| Les os et les poids de chaque sommet, 16 octets | `meshes.vertex_joints()` | Déjà sur le GPU, à lier à chaque frame |
| Pour chaque objet, où trouver les siens : un `Skin`, 8 octets | `meshes.skin(object)` | À chaque frame, dans la liste des objets |

Côté shader, `skinning.glsl` fait le reste :

```glsl
#extension GL_GOOGLE_include_directive : require
#define JOINT_MATRICES_BINDING 4
#define VERTEX_JOINTS_BINDING 5
#include "skinning.glsl"

struct Object {
    mat4 world_from_object;
    uint material;
    Skin skin;
};

void main() {
    Object object = objects[gl_InstanceIndex];
    mat4 world_from_mesh = world_from_vertex(object.skin, object.world_from_object);
    gl_Position = clip_from_world * world_from_mesh * vec4(position, 1.0);
    // La normale et la tangente suivent la même matrice.
}
```

- **Un seul pipeline suffit.** Pour un mur, `skin` vaut `Skin::RIGID`, et `world_from_vertex` rend la matrice de l'objet. Murs et personnages partent donc dans le même dessin indirect.
- **`Vertex` garde ses 48 octets** : les poids sont à part, et un décor n'en paie pas le prix.
- **Un `Renderer` sans `skinning.glsl`** montre le personnage au bon endroit, mais raide.

La passe complète est dans l'exemple [`1031_skinning`](../../oxydoras-example/examples/1031_skinning/scene_pass.rs), prête à copier. Son shader se compile avec [l'option `-I`](../../oxydoras-example/README.md#ajouter-un-exemple).

## SortedObjects

Un objet transparent se mélange à ce qui est déjà dans l'image. Il faut donc dessiner les vitres après tout le reste, de la plus loin à la plus proche. `SortedObjects` range les objets dans cet ordre, une fois par caméra, et choisit les faces à montrer pour chacun :

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, RenderFrame, SortedObjects};
use oxydoras_ext_vulkan::toolkit::pipeline::Pipeline;

fn draw(frame: &RenderFrame, meshes: &GpuMeshes, materials: &GpuMaterials, opaque: &Pipeline, blended: &Pipeline) -> Result<(), GameError> {
    let sorted = SortedObjects::new(&frame.view.objects, frame.view.cameras.main(), materials, meshes);
    for object in sorted.objects() {
        // ... remplir la liste envoyée au shader, dans cet ordre
    }
    frame.commands.bind_graphic_pipeline(opaque);
    sorted.draw_opaque(frame, meshes)?;
    frame.commands.bind_graphic_pipeline(blended);
    sorted.draw_blended(frame, meshes)?;
    Ok(())
}
```

**Deux pipelines** suffisent. Celui du verre a en plus `with_blending()`, et `depth_write_enable: false` : une vitre ne doit pas cacher la suivante. Les deux ont `dynamic_states: &SortedObjects::DYNAMIC_STATES`.

**Les faces** se choisissent au moment de dessiner, sans changer de pipeline :

- un matériau `double_sided` montre les deux ;
- un objet en miroir, avec une échelle négative, voit ses triangles tourner dans l'autre sens. Le GPU prendrait l'avant pour l'arrière, et montrerait l'intérieur de l'objet.

**Le fragment shader** a deux lignes à ajouter. `surface.opacity` vaut 1 pour un objet opaque, 0 ou 1 pour une découpe :

```glsl
Surface surface = read_surface(material_index, world_position, world_normal, world_tangent, uv);
if (surface.opacity == 0.0) {
    discard; // ni couleur, ni profondeur : on voit ce qui est derrière
}
pixel = vec4(reflected_light(surface) + surface.emissive, surface.opacity);
```

`read_surface` retourne aussi la normale quand on voit l'arrière d'une face, pour l'éclairer du bon côté.

Un `Renderer` sans transparence peut se passer de `SortedObjects` : il appelle `GpuMeshes::draw_objects` lui-même.

## GpuTextures

Toutes les textures sont dans un seul tableau, que le fragment shader lit par un numéro. C'est ce qu'on appelle le **bindless** : changer de texture ne demande aucune commande. [`material.glsl`](#gpumaterials) déclare ce tableau et le lit.

`set_layout()` va au `PipelineLayout`, et `set()` se lie avant de dessiner. Le tableau a 4096 places. Un matériau sans texture lit une texture blanche : le shader n'a pas de cas à part.

## GpuMaterials

Tous les matériaux sont dans un seul storage buffer. [`material.glsl`](../../oxydoras-core/shaders/material.glsl) le déclare, et lit un matériau avec toutes ses textures :

```glsl
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require
#define MATERIALS_BINDING 2
#include "material.glsl"

// `Surface` contient la couleur, la normale, le métal, la rugosité, l'occlusion, l'émission et l'opacité de ce pixel.
Surface surface = read_surface(material_index, world_position, world_normal, world_tangent, uv);
```

Le tableau des textures doit être le set 1, sauf si `TEXTURES_SET` est défini avant l'include. Un shader sans éclairage peut ne lire que la couleur, et éviter trois textures :

```glsl
Material material = materials[material_index];
vec3 color = material.base_color * read_texture(material.base_color_texture, uv).rgb;
```

- `index(handle)` donne le numéro à envoyer avec chaque objet.
- `buffer()` est à lier **à chaque frame** : le buffer change quand il grandit.

## Les lumières

![Des boules de plastique et d'or, de plus en plus rugueuses de gauche à droite](images/lumieres.png)

Deux morceaux vont ensemble : `push_lighting`, qui envoie les [lumières de la scène](05-scene.md#les-lumières), et [`lighting.glsl`](../../oxydoras-core/shaders/lighting.glsl), qui calcule l'éclairage. Ta passe et ton shader restent à toi : ils appellent seulement ces deux-là.

Dans la passe, un storage buffer de plus, lu par le fragment shader :

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::{RenderFrame, push_lighting};
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;

fn link_lighting(frame: &RenderFrame, frame_set: &DescriptorSet) -> Result<(), GameError> {
    // Une fois par caméra : les reflets dépendent d'où on regarde.
    frame_set.link(3, &push_lighting(frame, frame.view.cameras.main())?)?;
    Ok(())
}
```

Dans le fragment shader, `reflected_light` donne la lumière renvoyée vers la caméra :

```glsl
#define LIGHTING_BINDING 3
#include "lighting.glsl"

// Avec la surface donnée par `read_surface` :
pixel = vec4(reflected_light(surface) + surface.emissive, 1.0);
```

Pour le compiler, `-I` dit où trouver le fichier inclus : `glslangValidator -V -Ioxydoras-core/shaders …`, depuis la racine du dépôt. Le `.spv` en contient une copie : si un fichier de `oxydoras-core/shaders` change, recompile tes shaders.

Pour chaque lumière, trois questions :

1. **Combien de lumière arrive ?** Moins avec la distance, rien au-delà de la portée ou hors du cône.
2. **Combien en reçoit la surface ?** Tout de face, la moitié à 60°, rien de dos.
3. **Combien en repart vers la caméra ?** Une part mate, de la couleur de l'objet, égale dans toutes les directions. Et un reflet, le plus fort quand la normale est à mi-chemin entre la lumière et la caméra : c'est le modèle de Blinn-Phong.

`roughness` étale le reflet et l'affaiblit d'autant. `metallic` supprime la part mate et donne au reflet la couleur de l'objet. Un métal lisse paraît donc presque noir en dehors de ses reflets : dans la réalité, il refléterait tout ce qui l'entoure, ce que le moteur ne fait pas.

L'**occlusion** n'assombrit que la lumière ambiante, celle qui vient de partout et n'atteint pas le fond d'un creux. Une lampe placée en face l'éclaire normalement.

- **Dessine en HDR**, avec un [tone mapping](09-effets.md#tone-mapping) : un reflet dépasse vite 1.
- Chaque pixel parcourt toutes les lumières. Une vingtaine ne pose pas de problème.

### Le relief

`read_surface` penche la normale d'une surface qui a une [normal map](06-ressources.md#les-normal-maps). Il lui faut la tangente. Dans le vertex shader, la tangente est le champ `tangent` de `Vertex`, au format `R32G32B32A32_SFLOAT`. La matrice de l'objet la tourne. `w` ne change que dans un miroir, où la droite et la gauche s'échangent :

```glsl
float mirror = determinant(mat3(object.world_from_object)) < 0.0 ? -1.0 : 1.0;
world_tangent = vec4(normalize(mat3(object.world_from_object) * tangent.xyz), tangent.w * mirror);
```

Un matériau sans normal map en lit une plate : le shader n'a pas de cas à part. Si ton vertex shader ne donne pas de tangente, passe `vec4(0.0)` : la normal map est alors sans effet. Pour ne faire que ce calcul, `mapped_normal` est dans [`surface.glsl`](../../oxydoras-core/shaders/surface.glsl), que les deux autres fichiers incluent.

## Presenter

C'est lui qui fait passer les images du `Renderer` à la fenêtre. `Application` s'en sert toute seule. Il ne connaît que la surface, pas la fenêtre : les tests l'utilisent pour dessiner sans écran. Voir [`005_presenter.rs`](../../oxydoras-core/tests/005_presenter.rs).

## Voir aussi

- Exemples [`1002_triangle_core`](../../oxydoras-example/examples/1002_triangle_core/renderer.rs), sans render graph, et [`1007_indirect_draw`](../../oxydoras-example/examples/1007_indirect_draw/main.rs), pour mesurer le dessin indirect. [`1019_lights`](../../oxydoras-example/examples/1019_lights/light_pass.rs), pour une passe éclairée, et [`1021_normal_maps`](../../oxydoras-example/examples/1021_normal_maps/relief_pass.rs), pour la même avec du relief. [`1024_transparency`](../../oxydoras-example/examples/1024_transparency/scene_pass.rs), pour la plus complète.
- Tests [`009_frame_arena.rs`](../../oxydoras-core/tests/009_frame_arena.rs), [`010_depth.rs`](../../oxydoras-core/tests/010_depth.rs), [`016_indirect_draw.rs`](../../oxydoras-core/tests/016_indirect_draw.rs), [`018_staging.rs`](../../oxydoras-core/tests/018_staging.rs), [`029_lights.rs`](../../oxydoras-core/tests/029_lights.rs), [`030_normal_maps.rs`](../../oxydoras-core/tests/030_normal_maps.rs), [`032_surface_textures.rs`](../../oxydoras-core/tests/032_surface_textures.rs), [`033_transparency.rs`](../../oxydoras-core/tests/033_transparency.rs), [`034_upload_budget.rs`](../../oxydoras-core/tests/034_upload_budget.rs).
