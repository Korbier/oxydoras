# 09. Chargement glTF

[Sommaire](README.md) · Précédent : [Streaming](08-streaming.md) · Suivant : [Éclairage Phong](10-phong.md)

> **Où en est-on ?** Les étapes 1 à 3 de la liste [Une taille raisonnable](#une-taille-raisonnable) sont faites : voir [Modèles 3D](../oxydoras-core/13-modeles.md). La suite est dans le [programme](programme.md#j7--les-vrais-modèles).

## But

Charger un modèle fait dans Blender : meshes, matériaux, textures, hiérarchie, puis squelettes et animations.

## Ce qu'on a déjà

- Le repère de la [fiche 04](04-ecs-et-scene.md#le-repère), choisi pour que glTF n'ait besoin d'aucune conversion.
- `SamplerDescription`, qui couvre tous les réglages d'un sampler glTF.

## Le crate `gltf`

Version 1.4.1. La dernière publication date de mai 2024, mais le format lui-même ne bouge plus. Il lit les `.gltf` et les `.glb`, et vérifie leur structure.

**Ne pas utiliser `gltf::import`**, sauf pour un premier essai : il lit et décode toutes les images d'un coup, sur un seul thread. Préférer `Gltf::open`, puis `gltf::import_buffers`, et envoyer chaque image comme une demande à part au thread de chargement.

## Trois étapes séparées

1. **Lire** : du fichier vers nos propres structures (`MeshData`, `MaterialData`, une liste de nœuds). Pas de Vulkan, pas d'ECS. Peut tourner dans le thread de chargement.
2. **Envoyer** : meshes et textures vers le GPU, par le [streaming](08-streaming.md).
3. **Créer les entités** : un nœud glTF, une entité. Elle peut exister avant que ses textures soient là.

Séparer la troisième permet de charger une fois et de créer dix exemplaires du même personnage.

## Correspondances

| glTF | Oxydoras | Remarque |
| --- | --- | --- |
| `node` | Entité avec `Transform` et `ChildOf` | `node.transform().decomposed()` donne position, rotation, échelle |
| `mesh` | Plusieurs meshes | Attention au nom : voir en dessous |
| `primitive` | Un `Mesh`, un matériau, un dessin | Une entité enfant par primitive |
| `material` | Une ligne de `MaterialData` | [Fiche 10](10-phong.md) |
| `texture` | Une image et un sampler | La même image peut servir à deux textures |
| `skin` | Une liste d'articulations | [Fiche 13](13-animation.md) |
| `camera`, `KHR_lights_punctual` | `Camera`, `PointLight`... | Les lumières demandent une option du crate |

**Un « mesh » glTF n'est pas un mesh du moteur.** Il contient plusieurs *primitives*, chacune avec son matériau. C'est la primitive qui correspond à un dessin.

## Lire une primitive

```rust
#[derive(Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

pub fn read_primitive(primitive: &gltf::Primitive, buffers: &[gltf::buffer::Data]) -> Result<MeshData, GltfError> {
    if primitive.mode() != gltf::mesh::Mode::Triangles {
        return Err(GltfError::ModeNotSupported);
    }

    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|data| data.0.as_slice()));
    let positions: Vec<_> = reader.read_positions().ok_or(GltfError::MissingPositions)?.collect();
    let vertex_count = positions.len();
    // Sans indices, les sommets se suivent.
    let indices: Vec<u32> = reader.read_indices().map_or_else(|| (0..vertex_count as u32).collect(), |indices| indices.into_u32().collect());
    // Un index hors du mesh ferait lire au GPU les sommets d'un autre.
    if indices.iter().any(|index| *index as usize >= vertex_count) {
        return Err(GltfError::IndexOutOfBounds);
    }

    let normals = reader.read_normals().map_or_else(|| compute_normals(&positions, &indices), |normals| normals.collect());
    let uvs = reader.read_tex_coords(0).map_or_else(|| vec![[0.0; 2]; vertex_count], |uvs| uvs.into_f32().collect());
    Ok(MeshData { positions, normals, uvs, indices })
}
```

`oxydoras-core` a depuis sa propre structure, `rendering::mesh::Mesh`, avec les sommets entrelacés (`Vertex`). C'est elle que cette fonction doit remplir, à la place de `MeshData`.

Le `reader` cache la grande variété des formats de stockage : entrelacés ou non, indices sur 8, 16 ou 32 bits, coordonnées compressées. C'est la principale raison d'utiliser ce crate.

`compute_normals` reste à écrire. La spécification demande des normales **plates** quand elles manquent : il faut alors dupliquer les sommets, un par coin de triangle.

## Les matériaux

- `alphaMode` : `OPAQUE` et `MASK` vont dans la passe opaque, avec `discard` pour le second. `BLEND` demande une passe transparente, triée du plus loin au plus près, avec `depth_write_enable: false`.
- `doubleSided` : `VK_CULL_MODE_NONE`, donc un autre pipeline. Dans le shader, retourner la normale si `gl_FrontFacing` est faux.
- **sRGB ou linéaire** : la couleur de base et l'émission sont en sRGB. La normal map, le métal et la rugosité, l'occlusion sont linéaires.
- Métal et rugosité partagent une texture : rugosité dans le vert, métal dans le bleu.

## Une taille raisonnable

Le format est vaste. Dans cet ordre :

1. Un `.glb` avec un seul mesh et sa couleur.
2. Hiérarchie, plusieurs primitives, textures.
3. Normal maps, avec les tangentes.
4. Transparence, deux faces, échelles négatives.
5. Squelettes et animations.

À **refuser avec un message clair** en attendant : *morph targets*, primitives autres que des triangles, et toute extension listée dans `extensionsRequired` qu'on ne gère pas. Une erreur « extension KHR_draco_mesh_compression non gérée » vaut bien mieux qu'un modèle à moitié affiché.

## Pièges

- **Index hors limites.** Un fichier abîmé peut en contenir. Le GPU lirait alors les sommets d'un autre mesh, ou de la mémoire quelconque. L'extrait vérifie : ne pas l'enlever.
- **Chemins des images.** Un `.gltf` peut citer `../../../autre/fichier.png`. Si le moteur charge un jour des fichiers venus d'internet, refuser tout ce qui sort du dossier du modèle.
- **Échelle négative.** La spécification demande d'inverser le sens des triangles quand le déterminant de la matrice est négatif. Toolkit fixe ce sens dans le pipeline. Le plus simple : inverser l'ordre des indices à la lecture, dans une copie du mesh réservée à ces nœuds.
- **Tangentes absentes.** Il faut les calculer avec l'algorithme MikkTSpace, celui de Blender (crate `mikktspace`). Une autre méthode laisse des coutures visibles.
- **Images sans espace de couleur déclaré.** Le crate `image` rend des octets, sans dire s'ils sont en sRGB. C'est l'usage dans le matériau qui décide. Une même image peut donc, en théorie, demander deux formats.
- **Tester sur un seul modèle.** Le dépôt [glTF-Sample-Assets](https://github.com/KhronosGroup/glTF-Sample-Assets) de Khronos a un modèle par difficulté.

## Fini quand

- **Tests** : un petit `.gltf` écrit à la main dans le dépôt (un triangle, deux nœuds), un index faux, une extension requise inconnue. Pas de gros fichier dans git.
- **Exemple** : un modèle Khronos choisi en ligne de commande. `Box`, `BoxTextured`, `DamagedHelmet` et `Sponza` s'affichent bien.
