# 04. ECS et scène

[Sommaire](README.md) · Précédent : [Entrées](03-entrees.md) · Suivant : [Snapshot de scène](05-snapshot.md)

## But

Représenter le contenu du jeu : des entités, leurs positions, leurs liens de parenté, la caméra et les lumières.

## Ce qu'on a déjà

Rien. Une seule contrainte vient du code existant : aucun objet Vulkan n'est `Send`, donc **aucun ne peut être un composant ou une ressource** de bevy_ecs. C'est une bonne nouvelle : le compilateur impose la séparation voulue.

## bevy_ecs, seul

`bevy_ecs` s'utilise sans le reste de Bevy. Version 0.20.1 au moment d'écrire, avec Rust 1.95 au minimum.

```toml
bevy_ecs = { version = "0.20", default-features = false, features = ["std"] }
```

- **Sans les options par défaut**, on retire surtout `bevy_reflect` et l'exécuteur asynchrone, dont on n'a pas l'usage.
- **`multi_threaded` plus tard.** Lancer les systèmes en parallèle a un coût fixe, inutile avec une dizaine de systèmes. L'activer ne demandera aucun changement de code.
- **Il change souvent** : 0.20 est sorti en octobre 2026. Figer la version, et lire le [guide de migration](https://bevy.org/learn/migration-guides/0-18-to-0-19/) avant de monter. Exemple récent : depuis la 0.19, une ressource est aussi un composant, donc un même type ne peut plus être déclaré comme les deux.

**Le cacher derrière nos propres types ?** Non. Un ECS, c'est surtout ses `Query` et ses paramètres de systèmes. Les envelopper reviendrait à tout réécrire. `alpha` écrira donc des systèmes bevy_ecs. En revanche, le renderer ne le voit jamais.

**bevy_app ?** Il apporte les plugins et une boucle principale. On a déjà la nôtre.

## Les étapes

Un `Schedule` par étape de la [game loop](02-fenetre-et-game-loop.md#trois-étapes-par-frame) :

```rust
/// Les étapes d'une frame. Chacune est un `Schedule` rangé dans le `World`.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FixedUpdate;
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Update;
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Extract;

pub fn new_world() -> World {
    let mut world = World::new();

    let mut update = Schedule::new(Update);
    update.add_systems(propagate_transforms);
    world.add_schedule(update);

    let mut extract = Schedule::new(Extract);
    extract.add_systems(extract_objects);
    world.add_schedule(extract);

    world.insert_resource(RenderSnapshot::default());
    world
}
```

Pour l'ordre entre systèmes, `.chain()` et `.before()` suffisent. Si deux systèmes touchent aux mêmes données sans ordre déclaré, le résultat peut changer d'un lancement à l'autre : `ScheduleBuildSettings::ambiguity_detection` les signale, à activer en debug.

## La hiérarchie

`ChildOf` et `Children` sont fournis par bevy_ecs. Détruire un parent détruit ses enfants.

Deux composants séparés, car ils n'ont pas le même propriétaire :

```rust
/// La place d'une entité par rapport à son parent. C'est ce que le jeu et les animations modifient.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(GlobalTransform)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

/// La place dans le monde. Calculée par `propagate_transforms`, jamais écrite ailleurs.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct GlobalTransform(pub Mat4);
```

`#[require(GlobalTransform)]` ajoute le second tout seul. Impossible de l'oublier.

```rust
/// Du parent vers les enfants. `ChildOf` et `Children` sont fournis par bevy_ecs, qui les garde cohérents.
pub fn propagate_transforms(roots: Query<(Entity, &Transform), Without<ChildOf>>, children: Query<&Children>, transforms: Query<&Transform>, mut globals: Query<&mut GlobalTransform>, mut stack: Local<Vec<(Entity, Mat4)>>) {
    stack.extend(roots.iter().map(|(entity, transform)| (entity, transform.matrix())));

    while let Some((entity, matrix)) = stack.pop() {
        if let Ok(mut global) = globals.get_mut(entity) {
            // N'écrit que si la valeur change : `Changed<GlobalTransform>` reste utile.
            global.set_if_neq(GlobalTransform(matrix));
        }
        for &child in children.get(entity).into_iter().flatten() {
            if let Ok(transform) = transforms.get(child) {
                stack.push((child, matrix * transform.matrix()));
            }
        }
    }
}
```

Cette version recalcule tout à chaque frame. Pour quelques milliers d'entités, c'est amplement suffisant. Elle a un avantage sur les versions incrémentales : elle est évidemment juste. `bevy_transform` en propose une plus rapide, à comparer le jour où une mesure le demande.

## Les composants de départ

| Composant | Contenu | Remarque |
| --- | --- | --- |
| `Transform`, `GlobalTransform` | Voir au-dessus | |
| `MeshRenderer` | `Handle<Mesh>`, `Handle<Material>` | Des handles, jamais des données : [fiche 07](07-ressources-et-materiaux.md) |
| `Camera` | Angle de vue, plans proche et lointain | Une ressource `ActiveCamera` désigne celle qui filme |
| `DirectionalLight`, `PointLight` | Couleur, intensité, portée | La position vient de `GlobalTransform` |
| `Name` | Fourni par bevy_ecs | Précieux dans l'inspecteur imgui |
| `AnimationPlayer` | Animation en cours, temps, vitesse | [Fiche 13](13-animation.md) |

## Le repère

À fixer une fois, et à écrire dans la documentation du crate. Mon conseil est de prendre celui de glTF, pour n'avoir **aucune conversion** à l'import :

- repère main droite, Y vers le haut, les caméras regardent vers -Z ;
- distances en mètres, angles en radians ;
- face avant dans le sens inverse des aiguilles d'une montre.

Vulkan a l'axe Y vers le bas et une profondeur de 0 à 1. Ce passage se fait à un seul endroit, la matrice de projection :

```rust
/// Une caméra regarde vers -Z, comme dans glTF. `glam::camera::rh::proj::vulkan` vise la profondeur de 0 à 1 et l'axe Y vers le bas de Vulkan.
pub fn clip_from_world(camera: &GlobalTransform, vertical_fov: f32, aspect_ratio: f32) -> Mat4 {
    let clip_from_view = glam::camera::rh::proj::vulkan::perspective(vertical_fov, aspect_ratio, 1000.0, 0.1); // 1 tout près, 0 au loin
    clip_from_view * camera.0.inverse()
}
```

glam 0.34 sépare les projections par API. Le module `vulkan` retourne Y lui-même : pas de `y_axis.y *= -1.0` à ajouter. Comme le retournement est dans la projection, un triangle dans le bon sens dans le monde l'est aussi à l'écran, ce qu'attend `PipelineDescription::cull_mode`.

## Qu'est-ce qu'une scène ?

Pas un type du moteur, au début. C'est **un ensemble d'entités sous une racine** :

- charger une scène crée une racine et ses enfants ;
- la quitter détruit la racine, et tout suit ;
- deux scènes peuvent cohabiter, par exemple un menu au-dessus du jeu.

Un format de fichier propre au moteur peut attendre longtemps : glTF décrit déjà une hiérarchie, des meshes, des caméras et des lumières, et Blender l'exporte.

## Pièges

- **Un système par petite chose.** Une fonction ordinaire appelée par un système reste préférable à dix systèmes qui se passent des données.
- **Mettre le renderer dans le `World`.** bevy_ecs le permet pour les types non `Send`, avec `insert_non_send`. Cela marcherait, mais tout système pourrait alors toucher à Vulkan. Le garder dans `Engine`.
- **`Changed<T>` se déclenche dès qu'on emprunte `&mut T`**, même sans rien changer. D'où `set_if_neq` dans la propagation.
- **L'échelle négative.** Un objet en miroir a ses triangles à l'envers, et le culling le fait disparaître. Se détecte avec `determinant() < 0`. glTF demande de le gérer : voir la [fiche 09](09-gltf.md#pièges).

## Fini quand

- **Tests** : propagation sur plusieurs niveaux, destruction d'un parent, projection d'un point connu.
- **Exemple `1004`** : un soleil, une planète, une lune. Seules trois rotations locales sont animées.
