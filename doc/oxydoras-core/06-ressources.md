# 06. Ressources

[Sommaire](README.md) · Précédent : [Scène et caméras](05-scene.md) · Suivant : [Rendu](07-rendu.md)

## Assets

Le jeu dépose ses ressources dans `Assets`, et reçoit un `Handle` pour chacune. Elles partent dans une file, que le `Renderer` envoie au GPU, quelques Mio par frame.

```mermaid
flowchart LR
    game["le jeu"] -- "add(mesh)" --> assets["Assets"]
    assets -- "Handle" --> game
    assets -- "file : AssetUpdates" --> gpu["GpuMeshes, GpuTextures,<br/>GpuMaterials"]
    game -- "SceneView : les handles" --> renderer["Renderer"]
    gpu --> renderer
```

```rust
use oxydoras_core::rendering::asset::{Assets, Material, Texture};
use oxydoras_core::error::CoreError;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::Appearance;

fn create_crate(assets: &Assets) -> Result<Appearance, CoreError> {
    let planks = assets.textures.add(Texture::from_fn(128, 128, |x, _| if x % 32 < 2 { [60, 35, 15, 255] } else { [150, 100, 55, 255] }))?;
    let wood = assets.materials.add(Material { roughness: 0.8, ..Material::textured(planks) });
    Ok(Appearance::new(assets.meshes.shape(Shape::Cube), wood))
}
```

`Assets::new` rend un couple : `assets` va au jeu, et `updates` au `Renderer`. `Assets` se clone, et tous les clones partagent les mêmes ressources, y compris dans un autre thread.

## Le chargement

Copier une grande texture d'un coup ferait sauter une image. Chaque frame a donc un budget, `renderer.upload_budget`, de 8 Mio par défaut. Une ressource plus grosse arrive par morceaux : une texture de 4096 pixels de côté pèse 85 Mio avec ses mipmaps, donc 11 frames.

**Un objet n'est dessiné qu'une fois complet** : son mesh, son matériau et toutes ses textures. Tu peux le poser dans la scène tout de suite, il apparaîtra tout seul.

Le handle reçu au début reste le même jusqu'à la fin, et donne à tout moment l'état de la ressource, avec `assets.textures.state(handle)`, et de même pour `meshes` et `materials` :

| `AssetState` | Sens |
| --- | --- |
| `Declared` | Le moteur sait comment l'obtenir, mais personne ne l'a demandée. Un matériau reste ainsi tant qu'une de ses textures l'est |
| `Reading` | Demandée : le thread de chargement la lit ou la calcule, ou finit les précédentes |
| `Queued { size }` | En mémoire, attend son tour. Un matériau attend ainsi ses textures |
| `Uploading { sent, size }` | En cours de copie vers le GPU, en octets |
| `Ready` | Sur le GPU |
| `Failed` | Illisible, ou pas de place sur le GPU. Une texture est remplacée par du magenta, un mesh n'est pas dessiné, et les journaux disent pourquoi |
| `Removed` | Enlevée |

Pour un écran de chargement, `progress` résume le tout :

```rust
use oxydoras_core::rendering::asset::Assets;

/// Appelée à chaque frame. `true` : la partie peut commencer.
fn update_loading_bar(assets: &Assets, bar: &mut f32) -> bool {
    let progress = assets.progress();
    *bar = progress.fraction(); // de 0 à 1
    progress.is_complete()
}
```

- Rien n'interdit d'ajouter une ressource pendant le jeu : elle prend le même chemin.
- **Changer de texture** : quand `materials.set` cite une texture encore en route, l'ancienne reste affichée jusqu'à son arrivée. N'enlève donc l'ancienne qu'une fois la nouvelle `Ready`.
- `assets.loading_report()` donne la liste de tout ce qui est en route, et [`loading_window`](10-debogage.md#suivre-un-chargement) l'affiche.
- L'ordre d'envoi suit [les priorités](#les-priorités). À chaque frame, les meshes passent quand même avant les textures : ils sont bien plus légers.
- La barre compte les octets. La taille d'un fichier pas encore lu est estimée d'après les autres : la barre recule un peu si le suivant est bien plus gros.

L'exemple [`1025_streaming`](../../oxydoras-example/examples/1025_streaming/main.rs) montre une barre, puis des ressources ajoutées pendant le jeu.

### Le thread de chargement

`add` attend une ressource déjà en mémoire, et calcule ses mipmaps ou ses tangentes sur place. Lire un PNG ou calculer un terrain de cette façon arrête le jeu. À la place, **déclare** la ressource : tu donnes la recette, un chemin ou une fonction, et tu reçois le handle tout de suite. Rien n'est lu avant la **demande**, et c'est le dessin qui s'en charge : dès qu'un objet de la scène en a besoin, le moteur réclame ce qui lui manque.

```rust
use oxydoras_core::rendering::asset::{Assets, Material, TextureKind};
use oxydoras_core::rendering::mesh::Mesh;
use oxydoras_core::scene::Appearance;

fn create_hill(assets: &Assets) -> Appearance {
    let rock = assets.textures.declare_file("rock.png", TextureKind::Color);
    let hill = assets.meshes.declare(|| Ok(Mesh::terrain(50.0, 200, |x, z| (x * 0.1).sin() * (z * 0.1).cos())));
    Appearance::new(hill, assets.materials.add(Material::textured(rock)))
}
```

```mermaid
flowchart LR
    draw["le dessin<br/>un objet visible"] -- "le plus proche d'abord" --> loader["thread de chargement<br/>lit, décompresse, calcule"]
    game["le jeu"] -- "request, avec sa priorité" --> loader
    loader -- "ressource prête à copier" --> renderer["Renderer"]
    renderer -- "8 Mio par frame" --> gpu["GPU"]
```

- **Le dessin ne demande que ce qui est dans la scène.** Un objet [caché](05-scene.md#montrer-et-cacher) ou pas encore posé n'est pas lu. Pour le préparer, le jeu le demande lui-même : `assets.textures.request(rock)`, et de même pour `meshes`, `materials` et `Model`. Demander un matériau demande aussi ses textures.
- Une ressource seulement déclarée ne compte pas dans `progress` : personne ne l'attend.
- `declare` prend une fonction qui renvoie un `Result`. Elle part dans l'autre thread : elle doit posséder ce qu'elle utilise, d'où le `move` quand elle se sert d'une variable. N'y mets pas de copie d'`Assets`, qui garderait tout en mémoire.
- `declare_file` lit les PNG et les JPEG. Donne `TextureKind::Data` pour une normal map.
- **Un échec** ne concerne que sa ressource : fichier absent, image abîmée, ou même panique dans ta fonction. Le jeu continue. Un nouveau `request` recommence la lecture.
- Il n'y a qu'un thread. Chaque fois qu'il finit une lecture, il prend la plus pressée de celles qui attendent.
- Il fait une pause quand 256 Mio attendent le GPU, pour ne pas remplir la mémoire.
- `remove` annule une demande en attente.

Pour un modèle glTF, voir [Le poser avant de l'avoir lu](13-modeles.md#le-poser-avant-de-lavoir-lu). L'exemple [`1026_endless_world`](../../oxydoras-example/examples/1026_endless_world/main.rs) calcule un monde sans fin pendant qu'on le survole.

### Les priorités

Chaque demande a une priorité, qui sert deux fois : pour choisir la prochaine lecture, puis le prochain envoi au GPU.

| `Priority` | Qui la donne | Sert à |
| --- | --- | --- |
| `Urgent` | Le jeu seulement | Un écran de chargement, une porte qui va s'ouvrir |
| `High` | La distance : moins de 30 mètres | Ce qui est devant le joueur |
| `Normal` | La distance : moins de 100 mètres | Le décor autour |
| `Low` | La distance : au-delà | L'horizon |
| `Background` | Le jeu seulement | Préparer la suite sans gêner le reste |

**Par défaut, la distance décide.** C'est celle entre la caméra et l'objet le plus proche qui se sert de la ressource, mesurée de nouveau à chaque frame : si le joueur avance, l'ordre change. À priorité égale, le plus proche passe d'abord.

**Le jeu peut imposer la sienne** avec `request_with` :

```rust
use oxydoras_core::rendering::asset::{Assets, Handle, Priority, PriorityDistances, Texture};
use oxydoras_core::scene::Model;

fn announce_the_boss(assets: &Assets, boss: &Model, portrait: Handle<Texture>) {
    boss.request_with(Priority::Urgent); // passe devant tout, même à l'autre bout de la carte
    assets.textures.request_with(portrait, Priority::Background);
}

/// Dans un petit donjon, 30 mètres, c'est déjà loin.
fn enter_the_dungeon(assets: &Assets) {
    assets.set_priority_distances(PriorityDistances { high: 8.0, normal: 20.0 });
}
```

- Une priorité imposée ne suit plus la distance, même quand l'objet devient visible. Un nouveau `request_with` la change, tant que la ressource attend.
- Une lecture commencée va à son terme : une demande `Urgent` passe juste après.
- La distance est mesurée jusqu'à l'**origine** de l'objet. Un sol de 200 mètres dont l'origine est au loin arrive donc après de petits objets proches : impose-lui une priorité, comme le jardin de l'exemple `1027_level`.

### Charger une pièce ou un niveau

`scene.request` demande tout ce qu'il faut pour une entité et ses enfants, cachés compris : meshes, matériaux, textures et modèles. Il renvoie un `LoadingGroup`, qui a **son propre avancement** : l'écran de chargement attend la première pièce, sans attendre le reste du niveau.

```rust
use bevy_ecs::prelude::Entity;
use oxydoras_core::rendering::asset::{Assets, Priority};
use oxydoras_core::scene::{Hidden, LoadingGroup, Scene};

/// Au début du niveau. La deuxième pièce est cachée derrière sa porte.
fn start_level(scene: &mut Scene, assets: &Assets, first_room: Entity, second_room: Entity) -> LoadingGroup {
    scene.world_mut().entity_mut(second_room).insert(Hidden);
    let first = scene.request(first_room, assets, Priority::Urgent);
    scene.request(second_room, assets, Priority::Background); // le thread s'en occupe quand il n'a rien de mieux à faire
    first
}

/// À chaque frame. `true` : la partie peut commencer.
fn update_loading_screen(first: &LoadingGroup, bar: &mut f32) -> bool {
    let progress = first.progress();
    *bar = progress.fraction();
    progress.is_complete()
}

/// Le joueur arrive devant la porte. `true` : elle peut s'ouvrir.
fn approach_door(scene: &mut Scene, assets: &Assets, second_room: Entity) -> bool {
    let is_ready = scene.request(second_room, assets, Priority::Urgent).progress().is_complete();
    if is_ready {
        scene.world_mut().entity_mut(second_room).remove::<Hidden>();
    }
    is_ready
}
```

- Une nouvelle demande peut augmenter la priorité d'une pièce, pas la baisser : une même texture peut servir dans deux pièces, et la plus pressée gagne.
- `request_all` fait pareil pour toute la scène.
- Ce que le jeu ajoute à la pièce après la demande n'est pas dans le groupe.

L'exemple [`1027_level`](../../oxydoras-example/examples/1027_level/main.rs) réunit tout : un hall derrière un écran de chargement, des pièces préparées pendant qu'on marche, puis un grand jardin que le dessin réclame au fur et à mesure.

## Mesh

Une liste de sommets, et trois indices par triangle. Les formes de base tiennent dans un cube d'un mètre centré sur l'origine : c'est le `Transform` qui leur donne leur taille.

| Forme | Créer | Handle |
| --- | --- | --- |
| Triangle, tourné vers +Z | `Mesh::triangle()` | `assets.meshes.shape(Shape::Triangle)` |
| Carré, tourné vers +Z | `Mesh::square()` | `assets.meshes.shape(Shape::Square)` |
| Cube | `Mesh::cube()` | `assets.meshes.shape(Shape::Cube)` |
| Sphère | `Mesh::sphere(rings)` | `assets.meshes.shape(Shape::Sphere)`, avec 16 bandes |
| Terrain | `Mesh::terrain(size, cells, height)` | `assets.meshes.add(…)` |

`shape` crée la forme à la première demande, puis rend toujours le même handle. Pour une forme à toi, remplis un `Mesh` :

```rust
use oxydoras_core::rendering::asset::{Assets, Handle};
use oxydoras_core::error::CoreError;
use oxydoras_core::glam::{Vec2, Vec3};
use oxydoras_core::rendering::mesh::{Mesh, Vertex};

/// Un panneau de `width` sur `height` mètres, tourné vers +Z et posé sur le sol.
fn create_panel(assets: &Assets, width: f32, height: f32) -> Result<Handle<Mesh>, CoreError> {
    let vertex = |x: f32, y: f32| Vertex { position: Vec3::new((x - 0.5) * width, y * height, 0.0), normal: Vec3::Z, uv: Vec2::new(x, 1.0 - y), ..Default::default() };
    let mesh = Mesh {
        vertices: vec![vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(1.0, 1.0), vertex(0.0, 1.0)],
        indices: vec![0, 1, 2, 2, 3, 0], // dans le sens inverse des aiguilles d'une montre
        ..Default::default()
    };
    assets.meshes.add(mesh)
}
```

- `add` vérifie le mesh, et renvoie `CoreError::MeshInvalid` si un indice dépasse.
- `add` calcule aussi la **tangente** de chaque sommet, s'il en manque une : `..Default::default()` suffit. Elle sert aux [normal maps](#les-normal-maps). Compte environ 2 ms pour 1 000 triangles, et 15 sans `--release` : pour un gros mesh, donne les tangentes toi-même, ou utilise [`declare`](#le-thread-de-chargement). `Mesh::terrain` donne déjà les siennes.
- Le moteur ne garde pas de copie. Pour changer une forme, ajoute la nouvelle, remplace le handle, puis enlève l'ancienne avec `remove`.

## Texture

Une image en mémoire : une largeur, une hauteur, et des pixels rouge, vert, bleu, opacité, ligne par ligne en partant du haut. `Texture::from_fn` calcule chaque pixel. La taille va jusqu'à 4096 de chaque côté.

`Textures::add` calcule aussi les **mipmaps**, des versions de plus en plus petites que le GPU lit de loin pour éviter le scintillement. Cela se passe sur le CPU, dans le thread qui appelle : pour de grandes textures, utilise [`declare`](#le-thread-de-chargement). `Texture::load` lit un PNG ou un JPEG, et [`declare_file`](#le-thread-de-chargement) fait de même sans arrêter le jeu. Les [modèles glTF](13-modeles.md) apportent leurs propres images.

`kind` dit ce que veulent dire les nombres. `TextureKind::Color`, par défaut, contient des couleurs en sRGB, que le GPU convertit. `TextureKind::Data` contient des nombres à lire tels quels, comme ceux d'une normal map.

L'opacité, le quatrième nombre, sert à la [transparence](#la-transparence).

## Material

L'aspect d'une surface. Finis toujours par `..Default::default()` : ton code n'aura pas à changer quand un champ arrivera.

| Champ | Par défaut | Sens |
| --- | --- | --- |
| `base_color` | Blanc | La couleur, de 0 à 1 |
| `base_color_texture` | `None` | Une texture, multipliée par `base_color` |
| `normal_map` | `None` | Une [normal map](#les-normal-maps), pour donner du relief |
| `surface_texture` | `None` | [Trois nombres par pixel](#la-texture-de-surface) : occlusion, rugosité et métal |
| `emissive` | Noir | La lumière émise. Peut dépasser 1 dans une image [HDR](09-effets.md#pourquoi-le-hdr) |
| `emissive_texture` | `None` | Une texture, multipliée par `emissive` : où la surface brille |
| `metallic` | 0 | 0 pour du plastique ou du bois, 1 pour un métal |
| `roughness` | 0,5 | 0 pour un miroir, 1 pour une surface mate |
| `transparency` | `Opaque` | Ce qu'on voit à travers la surface : [découpe ou verre](#la-transparence) |
| `double_sided` | `false` | `true` pour voir la surface des deux côtés, comme une feuille ou un drapeau |

`metallic` et `roughness` se voient avec un shader qui calcule l'[éclairage du moteur](07-rendu.md#les-lumières), comme ceux des exemples à partir de `1019_lights`. Les exemples précédents et le casse-briques ne s'en servent pas.

Un matériau sert à autant d'entités qu'on veut, et `set` les change toutes d'un coup :

```rust
use oxydoras_core::rendering::asset::{Assets, Handle, Material};
use oxydoras_core::glam::Vec3;

fn switch_lamps(assets: &Assets, lamp: Handle<Material>, on: bool) {
    let emissive = if on { Vec3::splat(8.0) } else { Vec3::ZERO };
    assets.materials.set(lamp, Material { emissive, ..Default::default() });
}
```

`materials.color(couleur)` rend toujours le même matériau pour la même couleur. **Attention** : `set` sur ce handle change tous les objets qui ont demandé cette couleur. Pour un objet à part, crée son matériau avec `add`.

`materials.shared(matériau)` fait la même chose avec un matériau complet. `SceneFile` s'en sert : relire un niveau ne crée pas de nouveaux matériaux.

## Les normal maps

![Un mur de briques : à gauche sans normal map, à droite avec](images/relief.png)

Ce mur n'a que deux triangles. À droite du trait, une normal map penche la normale de chaque pixel : la lumière accroche les joints. La forme ne change pas, et de profil le mur reste plat.

`Texture::normal_map` la calcule à partir d'une hauteur, en pixels :

```rust
use oxydoras_core::error::CoreError;
use oxydoras_core::rendering::asset::{Assets, Handle, Material, Texture};

/// Des planches, séparées par des rainures profondes de 3 pixels.
fn planks(assets: &Assets) -> Result<Handle<Material>, CoreError> {
    let relief = Texture::normal_map(256, 256, |x, _| if x % 64 < 4 { -3.0 } else { 0.0 });
    let normal_map = Some(assets.textures.add(relief)?);
    Ok(assets.materials.add(Material { normal_map, ..Default::default() }))
}
```

Pour des pixels venus d'ailleurs, donne `kind: TextureKind::Data` à la texture. Avec des couleurs, le relief serait faux, et le moteur l'écrit dans les traces.

- **Les couleurs** : rouge vers la droite de l'image, vert vers le haut, bleu vers l'extérieur, comme dans glTF et Blender. Avec une normal map faite pour DirectX, les bosses deviennent des creux : son vert est à l'envers.
- **La tangente** d'un sommet est la direction de la droite de la texture, sur le mesh. Sans elle, le shader ne saurait pas dans quel sens pencher la normale. Le moteur la calcule avec MikkTSpace, comme Blender : une autre méthode ferait apparaître des coutures.
- **Le shader** doit s'en servir : voir [Rendu](07-rendu.md#le-relief). L'exemple [`1021_normal_maps`](../../oxydoras-example/examples/1021_normal_maps/main.rs) est complet.

## La texture de surface

![Des plaques peintes et usées : à gauche sans texture de surface, à droite avec](images/surfaces.png)

Un objet réel n'est pas fait d'une seule matière. Ici, un seul matériau couvre le mur, mais à droite `surface_texture` dit à chaque pixel s'il est peint ou en acier nu. À gauche, l'acier n'est que du plastique gris.

| Couleur | Ce qu'elle contient | 0 | 255 |
| --- | --- | --- | --- |
| Rouge | L'occlusion | Le fond d'un creux : aucune lumière ambiante | À découvert |
| Vert | La rugosité, multipliée par `roughness` | Un miroir | `roughness` |
| Bleu | Le métal, multiplié par `metallic` | Du plastique, de la peinture | `metallic` |

```rust
use oxydoras_core::error::CoreError;
use oxydoras_core::rendering::asset::{Assets, Handle, Material, Texture, TextureKind};

/// Des bandes de métal lisse et de caoutchouc mat.
fn stripes(assets: &Assets) -> Result<Handle<Material>, CoreError> {
    let surface = Texture::from_fn(256, 256, |x, _| if x % 64 < 32 { [255, 60, 255, 255] } else { [255, 230, 0, 255] });
    let surface = Texture { kind: TextureKind::Data, ..surface };
    // À 1, ces deux nombres laissent la texture décider seule.
    Ok(assets.materials.add(Material { surface_texture: Some(assets.textures.add(surface)?), metallic: 1.0, roughness: 1.0, ..Default::default() }))
}
```

- **`TextureKind::Data`** est nécessaire ici aussi : ce sont des nombres, pas des couleurs. `emissive_texture`, elle, contient des couleurs.
- **Une surface qui brille n'éclaire pas les autres.** Pour cela, ajoute une [lumière](05-scene.md#les-lumières) au même endroit.
- **Le métal paraît sombre** loin des reflets des lampes, car le moteur ne reflète pas le décor. Un peu de lumière ambiante aide.
- **Le shader** doit appeler `read_surface` : voir [Rendu](07-rendu.md#gpumaterials). L'exemple [`1023_surface_textures`](../../oxydoras-example/examples/1023_surface_textures/main.rs) coupe chaque texture avec une touche.

## La transparence

![Un grillage et des plantes découpés, des vitres de couleur, et un F à côté de son reflet](images/transparence.png)

`Material::transparency` dit quoi faire de l'opacité de `base_color_texture` :

| `Transparency` | Ce qu'on voit | Pour |
| --- | --- | --- |
| `Opaque` | La couleur, sans regarder l'opacité | Presque tout |
| `Cutout { threshold }` | Rien sous le seuil, une surface opaque au-dessus | Un grillage, des feuilles |
| `Blended { opacity }` | Un mélange avec ce qui est derrière. `opacity` multiplie l'opacité de la texture | Du verre, un hologramme |

```rust
use oxydoras_core::error::CoreError;
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::asset::{Assets, Material, Texture, Transparency};

fn window_and_fence(assets: &Assets) -> Result<[Material; 2], CoreError> {
    let glass = Material { transparency: Transparency::Blended { opacity: 0.3 }, ..Material::color(Vec3::new(0.2, 0.5, 1.0)) };
    // Des barreaux verticaux, et rien entre eux.
    let bars = Texture::from_fn(64, 64, |x, _| [180, 180, 180, if x % 16 < 4 { 255 } else { 0 }]);
    let fence = Material { transparency: Transparency::Cutout { threshold: 0.5 }, double_sided: true, ..Material::textured(assets.textures.add(bars)?) };
    Ok([glass, fence])
}
```

- **Préfère la découpe** quand elle suffit. Elle se dessine avec les objets opaques, sans question d'ordre.
- **Le verre se dessine en dernier**, de l'objet le plus loin au plus proche. Le tri se fait par objet : deux vitres qui se traversent, ou les faces d'un même objet creux, peuvent se mélanger dans le mauvais ordre.
- **Le reflet d'une lampe** sur du verre pâlit avec `opacity`, comme sa couleur.
- **Le `Renderer`** doit suivre : voir [Rendu](07-rendu.md#sortedobjects). L'exemple [`1024_transparency`](../../oxydoras-example/examples/1024_transparency/main.rs) est complet. Les exemples plus anciens et le casse-briques ne montrent pas la transparence.

## Libérer

| Après `remove` | Les entités qui l'utilisent encore |
| --- | --- |
| Mesh | Ne sont plus dessinées |
| Texture | Montrent du magenta à sa place |
| Matériau | Deviennent magenta |

La mémoire n'est rendue que lorsque le GPU a fini : `remove` ne présente aucun risque pendant que le jeu tourne.

## Voir aussi

- Exemples [`1006_meshes`](../../oxydoras-example/examples/1006_meshes/main.rs), [`1008_materials`](../../oxydoras-example/examples/1008_materials/main.rs), [`1009_textures`](../../oxydoras-example/examples/1009_textures/main.rs), [`1021_normal_maps`](../../oxydoras-example/examples/1021_normal_maps/main.rs), [`1023_surface_textures`](../../oxydoras-example/examples/1023_surface_textures/main.rs), [`1024_transparency`](../../oxydoras-example/examples/1024_transparency/main.rs), [`1025_streaming`](../../oxydoras-example/examples/1025_streaming/main.rs), [`1026_endless_world`](../../oxydoras-example/examples/1026_endless_world/main.rs), [`1027_level`](../../oxydoras-example/examples/1027_level/main.rs).
- Tests [`011_meshes.rs`](../../oxydoras-core/tests/011_meshes.rs), [`015_meshes.rs`](../../oxydoras-core/tests/015_meshes.rs), [`017_materials.rs`](../../oxydoras-core/tests/017_materials.rs), [`019_textures.rs`](../../oxydoras-core/tests/019_textures.rs), [`030_normal_maps.rs`](../../oxydoras-core/tests/030_normal_maps.rs), [`032_surface_textures.rs`](../../oxydoras-core/tests/032_surface_textures.rs), [`033_transparency.rs`](../../oxydoras-core/tests/033_transparency.rs), [`034_upload_budget.rs`](../../oxydoras-core/tests/034_upload_budget.rs), [`035_loading_thread.rs`](../../oxydoras-core/tests/035_loading_thread.rs), [`036_priorities.rs`](../../oxydoras-core/tests/036_priorities.rs).
