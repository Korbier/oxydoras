# 13. Modèles 3D

[Sommaire](README.md) · Précédent : [Audio](12-audio.md)

Un modèle fait dans Blender, ou trouvé sur internet, arrive dans le jeu par un fichier **glTF** : `.glb`, qui contient tout, ou `.gltf`, du texte à côté de ses images et de ses données.

![Un modèle dessiné par l'exemple 1022](images/robots.png)

## Du fichier à l'écran

```mermaid
flowchart LR
    disk["lantern.glb"] -- "ModelFile::load" --> file["ModelFile<br/>sommets et pixels,<br/>en mémoire"]
    file -- "upload" --> model["Model<br/>des handles"]
    model -- "spawn" --> a["des entités"]
    model -- "spawn" --> b["d'autres entités"]
```

```rust
use oxydoras_core::error::CoreError;
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::scene::{ModelFile, Scene, Transform};

fn light_the_street(scene: &mut Scene, assets: &Assets) -> Result<(), CoreError> {
    let lantern = ModelFile::load("lantern.glb")?.upload(assets)?;
    for x in 0..10 {
        let root = lantern.spawn(scene.world_mut()).root();
        scene.world_mut().entity_mut(root).insert(Transform::from_translation(Vec3::X * x as f32 * 5.0));
    }
    Ok(())
}
```

- **`load`** lit et vérifie le fichier. Il ne connaît ni le GPU, ni la scène.
- **`upload`** envoie les meshes, les textures et les matériaux, une seule fois.
- **`spawn`** crée les entités d'un exemplaire. Dix lanternes partagent le même mesh sur le GPU.

Garde le `Model` tant que tu veux créer des exemplaires : charger deux fois le même fichier enverrait tout deux fois.

`load` et `upload` bloquent le jeu : les images sont décompressées dans l'un, les mipmaps et les tangentes calculées dans l'autre. Compte environ 0,5 seconde pour une lanterne et ses grandes textures, et dix fois plus sans `--release`. Fais-le avant d'entrer dans un niveau. Le chargement dans un thread à part viendra avec le [streaming](../feuille-de-route/08-streaming.md).

## Les nœuds deviennent des entités

Un fichier glTF est un arbre de **nœuds** : un bras porte une main, qui porte des doigts. Chacun devient une entité, avec son `Transform`, son nom et son parent. La racine s'ajoute au-dessus : c'est elle qui place le modèle.

Le jeu retrouve un nœud par son nom, et peut lui donner ses propres enfants :

```rust
use bevy_ecs::prelude::*;
use oxydoras_core::error::CoreError;
use oxydoras_core::scene::{Model, Scene};

/// Pose un robot dans la scène, avec une épée dans la main.
fn arm_the_robot(scene: &mut Scene, robot: &Model, sword: &Model) -> Result<(), CoreError> {
    let robot = robot.spawn(scene.world_mut());
    let sword = sword.spawn(scene.world_mut());
    let hand = robot.entity("right hand")?;
    scene.world_mut().entity_mut(sword.root()).insert(ChildOf(hand));
    Ok(())
}
```

**Un piège de vocabulaire.** Un « mesh » de glTF peut avoir plusieurs matériaux. Il est découpé en *primitives*, une par matériau, et c'est la primitive qui correspond à un `Mesh` du moteur. Un nœud à trois matériaux donne donc une entité, et trois enfants sans nom qui portent les `Appearance`.

## Les matériaux

Chaque matériau du fichier devient un [`Material`](06-ressources.md#material), avec toutes ses textures. glTF range l'occlusion d'un côté, le métal et la rugosité de l'autre, parfois dans deux images. `load` les réunit alors en une seule [texture de surface](06-ressources.md#la-texture-de-surface), à la taille de la plus grande : le shader n'en lit qu'une par pixel.

Un modèle en métal paraît plus sombre que dans Blender : le moteur ne reflète que les lampes, pas le décor.

## La taille

Rien n'oblige un modèle à mesurer une taille raisonnable. `ModelFile::bounds` donne les deux coins opposés de la boîte qui le contient, de quoi le mettre à l'échelle avec le `Transform` de sa racine. L'exemple `1022_models` le fait.

## Un fichier imparfait

| Dans le fichier | Ce qui se passe |
| --- | --- |
| Données abîmées, indice trop grand, boucle de nœuds | Refusé : `ModelInvalidGltf` ou `ModelInvalidContent`, et la cause dit où |
| Extension obligatoire (`extensionsRequired`) | Refusé, avec son nom |
| Points, lignes, ou triangles en bande | Refusé |
| Couleur dont l'image est illisible | Magenta, et un avertissement. Le reste s'affiche |
| Image de métal et de rugosité illisible | Pas de métal, et un avertissement |
| Normal map illisible | Une surface plate, et un avertissement |
| Ce que le moteur ne montre pas encore | Ignoré, et un avertissement en donne la liste |
| Normales absentes | Des facettes, comme le demande glTF |
| Image de plus de 4096 pixels | Réduite, et un avertissement |

## Ce qui n'est pas encore lu

- La transparence et les matériaux à deux faces. Un objet en miroir (échelle négative) montre l'intérieur de ses faces.
- Les squelettes et les animations : le modèle garde sa pose de départ.
- Les secondes coordonnées de texture. Une occlusion qui s'en sert est ignorée, car ses ombres tomberaient au mauvais endroit.
- Les caméras et les lumières du fichier, les couleurs des sommets, et les réglages de lecture des textures : une texture se répète toujours, et ses pixels sont toujours lissés.

## Libérer

`model.remove(assets)` libère les meshes, les textures et les matériaux. Détruis d'abord les exemplaires, avec `despawn` sur leur racine.

## Voir aussi

- L'exemple [`1022_models`](../../oxydoras-example/examples/1022_models/main.rs), qui ouvre n'importe quel modèle. Khronos en propose [des dizaines](https://github.com/KhronosGroup/glTF-Sample-Assets).
- Le test [`031_models.rs`](../../oxydoras-core/tests/031_models.rs).
- La [fiche glTF](../feuille-de-route/09-gltf.md), pour ce qui reste à faire.
