# 05. Snapshot de scène

[Sommaire](README.md) · Précédent : [ECS et scène](04-ecs-et-scene.md) · Suivant : [Renderer](06-renderer.md)

## But

Donner au rendu une photo de la scène, figée, qui ne dépend plus du `World`.

## Pourquoi une copie

- **Le rendu et la simulation deviennent indépendants.** La simulation peut préparer la frame suivante sans déranger celle en cours.
- **Le renderer se teste sans ECS.** On remplit un `RenderSnapshot` à la main, on dessine, on vérifie les pixels.
- **Le coût est faible.** Une matrice et quelques index par objet visible, soit environ 1 Mio pour 10 000 objets. C'est la même donnée qu'il faudrait de toute façon écrire pour le GPU.
- **On peut l'enregistrer.** Un snapshot sauvegardé rejoue un bug de rendu à l'identique.

## Ce qu'il contient

```rust
/// Tout ce que le rendu a besoin de savoir d'une frame, et rien d'autre. Ni `Entity`, ni référence vers le `World`.
#[derive(Resource, Debug, Default)]
pub struct RenderSnapshot {
    pub camera: CameraSnapshot,
    pub objects: Vec<ObjectSnapshot>,
    /// Les matrices de tous les squelettes, bout à bout. Un objet animé y cite son début.
    pub joints: Vec<Mat4>,
}

#[derive(Debug, Clone, Copy)]
pub struct ObjectSnapshot {
    pub world_from_model: Mat4,
    pub mesh: Handle<Mesh>,
    pub material: Handle<Material>,
    pub first_joint: Option<u32>,
}

impl RenderSnapshot {
    /// Vide les listes sans rendre leur mémoire : après quelques frames, l'extraction n'alloue plus.
    pub fn clear(&mut self) {
        self.objects.clear();
        self.joints.clear();
    }
}
```

S'y ajoutent, au fil des fiches : les lumières, les données d'imgui, la taille de la fenêtre, les réglages du rendu.

**La règle : des valeurs, jamais des références.** Ni `Entity`, ni `Arc<Mutex<..>>`, ni objet Vulkan. Pour s'en assurer, une ligne de test suffit : `fn check<T: Send + 'static>() {}`, puis `check::<RenderSnapshot>()`.

Si le rendu doit renvoyer quelque chose, par exemple l'objet sous la souris, c'est un message dans l'autre sens et non une écriture dans le snapshot.

## L'extraction

Un système par sujet, dans le `Schedule` `Extract`, qui tourne en dernier :

```rust
fn extract_objects(mut snapshot: ResMut<RenderSnapshot>, objects: Query<(&GlobalTransform, &MeshRenderer)>) {
    snapshot.clear();
    snapshot.objects.extend(objects.iter().map(|(transform, renderer)| ObjectSnapshot { world_from_model: transform.0, mesh: renderer.mesh, material: renderer.material, first_joint: None }));
}
```

Avec plusieurs systèmes, `clear` sort dans son propre système, placé en premier. Sinon, l'un efface ce que l'autre vient d'écrire.

C'est ici que se fait le premier tri : ni objets cachés, ni meshes sans matériau. Le culling par la caméra peut s'y ajouter, voir la [fiche 14](14-dessin-indirect.md#culling-sur-le-cpu).

## Sans allocation

```rust
/// Prend l'image de la frame, et laisse `recycled` à sa place : deux snapshots tournent, sans copie ni allocation.
pub fn take_snapshot(world: &mut World, recycled: RenderSnapshot) -> RenderSnapshot {
    std::mem::replace(&mut *world.resource_mut::<RenderSnapshot>(), recycled)
}
```

Avec un seul thread, deux snapshots tournent : l'un se remplit, l'autre se dessine. `clear` garde la mémoire des `Vec`. Après quelques frames, plus rien n'est alloué.

Avec un thread de rendu, il en faudra trois, et un canal borné à une place dans chaque sens. Le reste du code ne change pas : c'est l'intérêt de l'avoir fait tôt.

## Snapshot des entrées

Tu l'as dans ton moteur actuel, et l'idée est bonne. Deux usages différents :

| Usage | Ce qu'il faut | Quand |
| --- | --- | --- |
| Donner les entrées à la simulation | `Input`, cloné ou déplacé dans le `World` au début du pas | Dès le début |
| Donner les entrées au rendu | Presque rien : la caméra est déjà calculée, et imgui a ses propres données | Seulement si une passe en a besoin, comme la sélection à la souris |

Je n'enverrais donc pas `Input` entier au rendu. S'il lui faut la position de la souris, un champ `cursor: Vec2` dans le snapshot est plus clair. En revanche, enregistrer les `Input` pas à pas permet de **rejouer une partie**, car la simulation est à pas fixe. C'est un excellent outil de débogage, presque gratuit.

## Pièges

- **Extraire avant la propagation.** Les objets ont une frame de retard sur leur parent : un personnage flotte légèrement au-dessus de sa monture. `Extract` tourne après `Update`.
- **Copier les données des meshes.** Un handle suffit. Si le snapshot dépasse quelques Mio, c'est qu'il contient trop.
- **L'ordre d'une `Query` n'est pas garanti.** Les objets transparents doivent être triés par distance, dans le renderer.

## Fini quand

- **Tests** : le nombre d'objets extraits, la réutilisation de la mémoire (`capacity` ne change plus), `RenderSnapshot: Send`.
- L'exemple `1004` passe par le snapshot, et `render/` ne contient pas un seul `use bevy_ecs`.
