# 14. Dessin indirect

[Sommaire](README.md) · Précédent : [Animation](13-animation.md) · Suivant : [Ensuite](15-ensuite.md)

## But

Dessiner des milliers d'objets avec quelques commandes, puis laisser le GPU décider lesquels sont visibles.

## Ce qu'on a déjà

- [`draw_indexed_indirect`](../../oxydoras-ext-vulkan/src/toolkit/command/command_buffer.rs) et `VkDrawIndexedIndirectCommand`, avec le test [`026_indirect_draw.rs`](../../oxydoras-ext-vulkan/tests/026_indirect_draw.rs).
- `use_multi_draw_indirect` et `use_draw_indirect_first_instance` dans `DeviceDescription`.
- Les choix de la [fiche 07](07-ressources-et-materiaux.md) : géométrie partagée, matériaux et textures par index. **Ils ont été faits pour cette fiche.**

- `GpuMeshes::draw`, dans core : l'étape 1 ci-dessous, avec le repli. Voir l'exemple [`1007_indirect_draw`](../../oxydoras-example/examples/1007_indirect_draw/main.rs). Il reste le culling, et un réglage dans imgui.

## Le principe

Au lieu d'appeler `draw_indexed` pour chaque objet, on écrit ses paramètres dans un buffer, et une seule commande les lit tous. `MeshRange::draw`, dans la [fiche 07](07-ressources-et-materiaux.md#la-géométrie-partagée), fabrique ces paramètres.

`first_instance` contient le numéro de l'objet. Le vertex shader le retrouve dans `gl_InstanceIndex`, qui en Vulkan **commence à `first_instance`**. C'est tout ce qui relie un dessin à ses données.

## Étape 1 : le CPU remplit

1. Regrouper les objets du snapshot par pipeline.
2. Écrire tous les `ObjectData`, puis toutes les commandes, dans l'arène de la frame.
3. Pour chaque pipeline : le lier, puis un seul `draw_indexed_indirect` sur sa partie du buffer.

Ce que l'on gagne : du temps CPU, car enregistrer 10 000 dessins coûte cher. Ce que l'on ne gagne pas : du temps GPU, qui dessine autant de triangles qu'avant. **Mesurer avant.** Sur un GPU intégré, le gain viendra surtout du culling.

Prévoir le repli : `PhysicalDevice::supports_multi_draw_indirect` peut répondre non. Il suffit alors d'appeler la même commande en boucle, avec `draw_count: 1`.

## Culling sur le CPU

À faire **avant** le culling sur le GPU, et peut-être à la place. Quelques milliers de tests de sphère tiennent bien en dessous de la milliseconde.

```rust
/// Les 6 plans du champ de la caméra, dans l'espace du monde. `xyz` pointe vers l'intérieur.
pub fn frustum_planes(clip_from_world: Mat4) -> [Vec4; 6] {
    let row = |index| clip_from_world.row(index);
    // Vulkan : -w <= x <= w, -w <= y <= w, 0 <= z <= w.
    [row(3) + row(0), row(3) - row(0), row(3) + row(1), row(3) - row(1), row(2), row(3) - row(2)].map(|plane| plane / plane.truncate().length())
}

/// Une sphère est visible si aucun plan ne la laisse entièrement dehors.
pub fn sphere_is_visible(planes: &[Vec4; 6], center: Vec3, radius: f32) -> bool {
    planes.iter().all(|plane| plane.dot(center.extend(1.0)) >= -radius)
}
```

La sphère vient du mesh au chargement. Son centre se transforme par la matrice de l'objet, et son rayon se multiplie par la plus grande des trois échelles.

## Étape 2 : le GPU choisit

Un compute shader teste chaque objet et écrit les commandes des seuls objets visibles. Il faut alors :

| Ajout | Pour |
| --- | --- |
| Pipelines compute et `vkCmdDispatch` | Lancer le shader |
| `STORAGE_BUFFER` et `INDIRECT_BUFFER` sur le même buffer | Écrit par le compute, lu par le dessin |
| `buffer_barrier` de `(COMPUTE_SHADER, SHADER_WRITE)` vers `(DRAW_INDIRECT, INDIRECT_COMMAND_READ)` | Attendre la fin du compute |
| `vkCmdDrawIndexedIndirectCount`, et l'option `drawIndirectCount` | Le GPU donne aussi le nombre de dessins |

Sans cette dernière commande, il existe un contournement : garder toutes les commandes, et mettre `instance_count` à zéro pour les objets cachés. C'est plus simple, et suffisant pour un premier essai.

Vient ensuite l'occlusion, ne pas dessiner ce qui est derrière un mur, avec une version réduite de l'image de profondeur. C'est un gros sujet, réservé aux scènes denses.

## Transparence

Les objets transparents se dessinent du plus loin au plus près. L'ordre des commandes dans le buffer est respecté : trier sur le CPU, puis dessiner en indirect fonctionne. Ils ne passent simplement pas par le culling sur le GPU, qui mélangerait l'ordre.

## Pièges

- **`first_instance` non nul sans l'option activée** : tous les objets se superposent au premier, ou rien ne s'affiche. La validation le signale.
- **`maxDrawIndirectCount`** limite le nombre de dessins par commande sur certains GPU.
- **`nonuniformEXT`** devient obligatoire : les matériaux se mélangent dans une même commande.
- **Déboguer.** Quand rien ne s'affiche, l'erreur est dans un buffer, pas dans le code. RenderDoc sait l'ouvrir. Garder aussi un réglage imgui pour revenir au dessin direct.

## Fini quand

- **Tests** : le frustum avec des sphères dedans, dehors et à cheval ; la même scène en direct et en indirect donne la même image, pixel par pixel.
- **Exemple** : 10 000 objets de formes et de matériaux différents. imgui affiche le nombre d'objets visibles et compare les deux méthodes.
