# 13. Modèles 3D

[Sommaire](README.md) · Précédent : [Audio](12-audio.md) · Suivant : [Galerie d'effets](14-galerie-effets.md)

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
        let root = lantern.spawn(scene.world_mut());
        scene.world_mut().entity_mut(root).insert(Transform::from_translation(Vec3::X * x as f32 * 5.0));
    }
    Ok(())
}
```

- **`load`** lit et vérifie le fichier. Il ne connaît ni le GPU, ni la scène.
- **`upload`** envoie les meshes, les textures et les matériaux, une seule fois.
- **`spawn`** crée les entités d'un exemplaire, et renvoie sa racine. Dix lanternes partagent le même mesh sur le GPU.

Garde le `Model` tant que tu veux créer des exemplaires : charger deux fois le même fichier enverrait tout deux fois.

`load` et `upload` bloquent le jeu : les images sont décompressées dans l'un, les mipmaps et les tangentes calculées dans l'autre. Compte environ 0,5 seconde pour une lanterne et ses grandes textures, et dix fois plus sans `--release`. Pour que le jeu continue pendant ce temps, déclare le modèle au lieu de le charger.

## Le poser avant de l'avoir lu

`Model::declare_file` donne un `Model` tout de suite, sans rien lire. `spawn` renvoie la racine sans attendre, et le [thread de chargement](06-ressources.md#le-thread-de-chargement) lit le fichier dès que le dessin rencontre cette racine :

```rust
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::scene::{Model, Scene, Transform};

fn place_a_robot(scene: &mut Scene, assets: &Assets) {
    let robot = Model::declare_file("robot.glb", assets);
    let root = robot.spawn(scene.world_mut());
    scene.world_mut().entity_mut(root).insert(Transform::from_translation(Vec3::X * 3.0));
}
```

La racine est vide, mais elle se place, tourne et avance déjà. Quand le fichier est lu, la `Scene` crée les autres entités sous elle, là où elle se trouve à ce moment. Elles apparaissent quand leurs meshes et leurs textures sont sur le GPU.

- `robot.state()` donne l'état du fichier : `Ready` veut dire qu'il est lu. Ses textures peuvent être encore en route.
- **Caché, il n'est pas lu.** `robot.request()` lance la lecture sans attendre le dessin, et `robot.request_with(Priority::Urgent)` lui donne sa [priorité](06-ressources.md#les-priorités). Pour toute une pièce, voir [Charger une pièce ou un niveau](06-ressources.md#charger-une-pièce-ou-un-niveau).
- **Un fichier refusé** laisse la racine vide, met l'état à `Failed`, et les journaux disent pourquoi. Un nouveau `request` recommence.
- `ModelFile::load` reste utile quand le jeu a besoin des sommets, pour une collision ou pour `bounds`.

## Les nœuds deviennent des entités

Un fichier glTF est un arbre de **nœuds** : un bras porte une main, qui porte des doigts. Chacun devient une entité, avec son `Transform`, son nom et son parent. La racine s'ajoute au-dessus : c'est elle qui place le modèle.

Le jeu retrouve un nœud par son nom, et peut lui donner ses propres enfants. La racine porte pour cela un composant, `SpawnedScene`, qui arrive en même temps que les autres entités :

```rust
use bevy_ecs::prelude::*;
use oxydoras_core::error::CoreError;
use oxydoras_core::scene::{Model, Scene, SpawnedScene};

/// Met une épée dans la main du robot. `false` si le robot n'est pas encore lu : à rappeler à la frame suivante.
fn arm_the_robot(scene: &mut Scene, robot: Entity, sword: &Model) -> Result<bool, CoreError> {
    let Some(parts) = scene.world().get::<SpawnedScene>(robot) else { return Ok(false) };
    let hand = parts.entity("right hand")?;
    let sword = sword.spawn(scene.world_mut()); // lue ou non, elle se tient déjà dans la main
    scene.world_mut().entity_mut(sword).insert(ChildOf(hand));
    Ok(true)
}
```

**Un piège de vocabulaire.** Un « mesh » de glTF peut avoir plusieurs matériaux. Il est découpé en *primitives*, une par matériau, et c'est la primitive qui correspond à un `Mesh` du moteur. Un nœud à trois matériaux donne donc une entité, et trois enfants sans nom qui portent les `Appearance`.

## Les matériaux

Chaque matériau du fichier devient un [`Material`](06-ressources.md#material), avec toutes ses textures, sa [transparence](06-ressources.md#la-transparence) et ses faces. glTF range l'occlusion d'un côté, le métal et la rugosité de l'autre, parfois dans deux images. `load` les réunit alors en une seule [texture de surface](06-ressources.md#la-texture-de-surface), à la taille de la plus grande : le shader n'en lit qu'une par pixel.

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

- Les squelettes et les animations : le modèle garde sa pose de départ.
- Les secondes coordonnées de texture. Une occlusion qui s'en sert est ignorée, car ses ombres tomberaient au mauvais endroit.
- Les caméras et les lumières du fichier, les couleurs des sommets, et les réglages de lecture des textures : une texture se répète toujours, et ses pixels sont toujours lissés.

## Libérer

`model.remove()` libère les meshes, les textures et les matériaux, ou annule la lecture. Détruis d'abord les exemplaires, avec `despawn` sur leur racine.

## Voir aussi

- L'exemple [`1022_models`](../../oxydoras-example/examples/1022_models/main.rs), qui ouvre n'importe quel modèle. Khronos en propose [des dizaines](https://github.com/KhronosGroup/glTF-Sample-Assets).
- L'exemple [`1026_endless_world`](../../oxydoras-example/examples/1026_endless_world/main.rs), qui pose des robots avant d'avoir lu leur fichier.
- Les tests [`031_models.rs`](../../oxydoras-core/tests/031_models.rs) et [`035_loading_thread.rs`](../../oxydoras-core/tests/035_loading_thread.rs).
- La [fiche glTF](../feuille-de-route/09-gltf.md), pour ce qui reste à faire.
