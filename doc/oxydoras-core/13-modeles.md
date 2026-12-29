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

## Les animations

![Des robots qui saluent, dans l'exemple 1030](images/animations.png)

Une **animation** est une liste de clés : « à 0,5 seconde, ce nœud a cette rotation ». Entre deux clés, le moteur calcule la valeur. Un `AnimationPlayer`, posé sur la racine du modèle, la joue :

```rust
use bevy_ecs::prelude::*;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::scene::{AnimationPlayer, Model, Scene};

fn add_a_robot(scene: &mut Scene, assets: &Assets) -> Entity {
    let robot = Model::declare_file("robot.glb", assets).spawn(scene.world_mut());
    scene.world_mut().entity_mut(robot).insert(AnimationPlayer::new("walk")); // lu ou non : elle commencera à son arrivée
    robot
}

/// Un système du jeu : le robot saute une fois, puis se remet à marcher.
fn land(mut robots: Query<&mut AnimationPlayer>) {
    for mut player in &mut robots {
        if player.is_finished() {
            player.play("walk");
        }
    }
}
```

| Pour | Écrire |
| --- | --- |
| Passer à une autre animation, en boucle | `player.play("run")`. Sans effet si elle est déjà jouée en boucle : on peut l'appeler à chaque pas |
| La jouer une seule fois | `player.play_once("jump")`, puis `player.is_finished()`. Le modèle garde la dernière pose |
| Changer de vitesse, ou reculer | `player.speed = 2.0`, ou un nombre négatif |
| Figer le modèle | `player.paused = true` |
| Régler le fondu, en secondes | `player.fade = 0.1`, ou 0 pour changer d'un coup |
| Décaler un exemplaire des autres | `player.seek(0.3)` : sinon, toute une troupe marche au pas |
| Connaître les noms et les durées | `model.animations()`, vide tant que le fichier n'est pas lu |

- **Un nom inconnu** donne un avertissement, avec la liste des noms du modèle, et le modèle garde sa pose de départ. Une animation sans nom dans le fichier s'appelle `animation 0`, `animation 1`, et ainsi de suite.
- **Le changement est progressif** : voir le fondu, juste après.
- **Une animation ne déplace pas le personnage dans le monde**, sauf si son auteur l'a voulu : « walk » marche en général sur place, et le jeu fait avancer la racine à la même vitesse.

### Le fondu

Un personnage qui court a une jambe en l'air. S'il s'arrête d'un coup, elle saute au sol en une image, et l'œil le remarque. À chaque `play` ou `play_once`, le moteur part donc de la pose affichée et rejoint la nouvelle animation en 0,2 seconde. Il n'y a rien à écrire :

```rust
use bevy_ecs::prelude::*;
use oxydoras_core::scene::AnimationPlayer;

#[derive(Component)]
struct Speed(f32);

/// À chaque pas. `play` est sans effet si l'animation est déjà jouée.
fn animate(mut characters: Query<(&Speed, &mut AnimationPlayer)>) {
    for (speed, mut player) in &mut characters {
        player.play(match speed.0 {
            0.0 => "idle",
            speed if speed < 2.0 => "walk",
            _ => "run",
        });
    }
}
```

- **Plus long**, le mouvement est plus doux, mais le personnage paraît mou. Pour un coup reçu, 0,05 seconde ou rien.
- **On peut l'interrompre** : le fondu suivant part de la pose du moment, sans saut.
- **L'ancienne animation n'avance plus** pendant le fondu : c'est sa dernière pose qui s'efface. Cela ne se voit pas sur 0,2 seconde, mais sur une seconde entière, le personnage paraît glisser.
- La toute première animation d'un modèle commence sans fondu, et `seek` saute toujours.

### Corriger un nœud après l'animation

`Scene::update` fait avancer les animations, **puis** lance les systèmes du jeu. Le jeu a donc le dernier mot : un mech peut marcher pendant qu'un système tourne son torse vers sa cible.

```rust
use bevy_ecs::prelude::*;
use oxydoras_core::glam::Quat;
use oxydoras_core::scene::Transform;

/// Sur le nœud « torso », trouvé avec `SpawnedScene`.
#[derive(Component)]
struct Aim(Quat);

fn turn_torsos(mut torsos: Query<(&Aim, &mut Transform)>) {
    for (aim, mut transform) in &mut torsos {
        transform.rotation = aim.0;
    }
}
```

Le système le refait à chaque pas, car l'animation remplace la rotation au pas suivant. Écris une rotation complète, comme ici, plutôt que d'ajouter à celle du `Transform` : sur un nœud que l'animation courante ne touche pas, elle s'ajouterait à chaque pas.

## Les personnages

![Un personnage qui marche, son squelette, puis sa course, dans l'exemple 1031](images/skinning.png)

Le bras d'un robot est fait de deux pièces rigides. Celui d'un personnage est d'un seul tenant, et sa **peau** se plie au coude. Pour cela, le fichier contient un **squelette**, et chaque sommet cite jusqu'à quatre os, avec un poids pour chacun. Près du coude, un sommet suit à moitié le bras et à moitié l'avant-bras.

Pour le jeu, rien ne change : `spawn` pose le personnage, et `AnimationPlayer` l'anime. **Un os est un nœud comme un autre**, donc une entité : on y accroche une épée, ou on tourne la tête vers le joueur, comme plus haut.

Il faut en revanche que le `Renderer` sache [déformer la peau](07-rendu.md#la-peau-des-personnages). Sinon, le personnage reste raide.

- L'entité qui montre la peau porte un composant [`Skeleton`](../../oxydoras-core/src/scene/skeleton.rs) : la liste de ses os. Le jeu peut aussi l'écrire lui-même, avec `Mesh::joints`, pour une créature qu'il fabrique.
- **La place de cette entité ne compte pas** : la peau est là où sont ses os. Pour déplacer le personnage, déplace la racine du modèle.
- **Détruire un os** ne casse rien, mais la peau qu'il tenait part ailleurs. Pour faire disparaître un bras, réduis plutôt son os avec `scale`.
- Un clic ou une collision ne voit pas la peau : seul le GPU connaît la place des sommets déformés.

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
| Clés d'animation dans le désordre, ou en nombre incorrect | Refusé |
| Squelette dont il manque un os, un poids ou une matrice | Refusé |
| Plus de quatre os par sommet | Les quatre premiers sont gardés, et un avertissement |
| Points, lignes, ou triangles en bande | Refusé |
| Couleur dont l'image est illisible | Magenta, et un avertissement. Le reste s'affiche |
| Image de métal et de rugosité illisible | Pas de métal, et un avertissement |
| Normal map illisible | Une surface plate, et un avertissement |
| Ce que le moteur ne montre pas encore | Ignoré, et un avertissement en donne la liste |
| Normales absentes | Des facettes, comme le demande glTF |
| Image de plus de 4096 pixels | Réduite, et un avertissement |

## Ce qui n'est pas encore lu

- Les déformations (« morph targets »), animées ou non.
- Les secondes coordonnées de texture. Une occlusion qui s'en sert est ignorée, car ses ombres tomberaient au mauvais endroit.
- Les caméras et les lumières du fichier, les couleurs des sommets, et les réglages de lecture des textures : une texture se répète toujours, et ses pixels sont toujours lissés.

## Libérer

`model.remove()` libère les meshes, les textures et les matériaux, ou annule la lecture. Détruis d'abord les exemplaires, avec `despawn` sur leur racine.

## Voir aussi

- L'exemple [`1022_models`](../../oxydoras-example/examples/1022_models/main.rs), qui ouvre n'importe quel modèle. Khronos en propose [des dizaines](https://github.com/KhronosGroup/glTF-Sample-Assets).
- L'exemple [`1026_endless_world`](../../oxydoras-example/examples/1026_endless_world/main.rs), qui pose des robots avant d'avoir lu leur fichier.
- L'exemple [`1030_animations`](../../oxydoras-example/examples/1030_animations/main.rs), où des robots marchent, saluent et sautent.
- L'exemple [`1031_skinning`](../../oxydoras-example/examples/1031_skinning/main.rs) : un personnage, ses os, et une foule de 100. Il ouvre aussi un autre modèle, comme [le renard de Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/Fox).
- L'exemple [`1032_character`](../../oxydoras-example/examples/1032_character/main.rs) : un personnage dirigé au clavier, suivi par la caméra. F compare les fondus.
- Les tests [`039_animations.rs`](../../oxydoras-core/tests/039_animations.rs), [`040_skeletons.rs`](../../oxydoras-core/tests/040_skeletons.rs) et [`041_animation_fade.rs`](../../oxydoras-core/tests/041_animation_fade.rs).
- Les tests [`031_models.rs`](../../oxydoras-core/tests/031_models.rs) et [`035_loading_thread.rs`](../../oxydoras-core/tests/035_loading_thread.rs).
- La [fiche glTF](../feuille-de-route/09-gltf.md), pour ce qui reste à faire.
