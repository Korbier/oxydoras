# 13. Animation

[Sommaire](README.md) · Précédent : [imgui](12-imgui.md) · Suivant : [Dessin indirect](14-dessin-indirect.md)

> **Où on en est** : jouer une animation et déformer une peau sont faits, avec `AnimationPlayer` et `Skeleton`. Reste le fondu entre deux animations. Voir [la documentation](../oxydoras-core/13-modeles.md#les-animations) et le [programme](programme.md#j10--du-mouvement). La suite de cette fiche date d'avant : les noms ont pu changer.

## But

Faire marcher un personnage : lire ses animations dans le glTF, faire bouger son squelette, et déformer son mesh.

## Ce qu'on a déjà

- La hiérarchie de la [fiche 04](04-ecs-et-scene.md#la-hiérarchie) : **une articulation est une entité ordinaire**, avec `Transform` et `ChildOf`. L'animation écrit dans `Transform`, et la propagation fait le reste.
- L'arène par frame, pour envoyer les matrices.

Ce choix a deux avantages : aucune hiérarchie particulière à écrire, et une épée s'attache à une main en devenant son enfant. Le coût, une entité par os, ne se verra pas avant plusieurs centaines de personnages.

## Trois étapes par frame

```mermaid
flowchart LR
    time["temps de l'animation"] -->|"échantillonner"| local["Transform des articulations"]
    local -->|"propagate_transforms"| world["GlobalTransform"]
    world -->|"× inverse bind"| palette["matrices dans le snapshot"]
    palette -->|"vertex shader"| skin["sommets déformés"]
```

## Échantillonner

Une animation glTF est un ensemble de pistes : une propriété (position, rotation, échelle) d'un nœud, avec des clés dans le temps.

```rust
/// Les clés d'une propriété animée. `times` est croissant et n'est pas vide, vérifié au chargement.
pub struct Track<T> {
    pub times: Vec<f32>,
    pub values: Vec<T>,
}

impl<T: Copy> Track<T> {
    /// `mix` mélange deux clés : `Vec3::lerp` ou `Quat::slerp`. Hors des clés, la première ou la dernière.
    pub fn sample(&self, time: f32, mix: impl Fn(T, T, f32) -> T) -> T {
        let next = self.times.partition_point(|key| *key <= time);
        if next == 0 {
            return self.values[0];
        }
        if next == self.times.len() {
            return self.values[next - 1];
        }
        let (start, end) = (self.times[next - 1], self.times[next]);
        mix(self.values[next - 1], self.values[next], (time - start) / (end - start))
    }
}
```

- **Les rotations avec `Quat::slerp`**, qui choisit de lui-même le chemin le plus court entre deux clés. Avec `lerp`, il faut normaliser ensuite.
- **`STEP`** : prendre la clé précédente, sans mélange.
- **`CUBICSPLINE`** : trois valeurs par clé (tangente d'entrée, valeur, tangente de sortie). Blender échantillonne en `LINEAR` par défaut, donc ce mode peut attendre, avec une erreur claire.

## Du squelette aux matrices

```rust
/// Les matrices que le vertex shader applique aux sommets, une par articulation, dans l'ordre de `skin.joints`.
///
/// `joint_worlds` : la place des articulations dans le monde. Les sommets passent directement du modèle au monde : la place
/// du mesh lui-même est ignorée, comme le demande glTF.
pub fn joint_matrices(joint_worlds: &[Mat4], inverse_bind_matrices: &[Mat4], output: &mut Vec<Mat4>) {
    output.extend(joint_worlds.iter().zip(inverse_bind_matrices).map(|(world, inverse_bind)| *world * *inverse_bind));
}
```

La matrice « inverse bind » ramène un sommet dans le repère de l'os, tel qu'il était à la création du mesh. La place actuelle de l'os l'emmène ensuite dans le monde.

**La place du mesh lui-même est ignorée.** La spécification glTF l'impose, et c'est l'erreur la plus fréquente : le personnage est alors déplacé deux fois. Pour un objet animé, `world_from_model` ne sert donc pas, et le shader utilise le mélange des os à la place :

```glsl
mat4 world_from_model = weights.x * joints[first_joint + joint_indices.x]
                      + weights.y * joints[first_joint + joint_indices.y]
                      + weights.z * joints[first_joint + joint_indices.z]
                      + weights.w * joints[first_joint + joint_indices.w];
```

Les matrices de tous les squelettes vont bout à bout dans `RenderSnapshot::joints`, et chaque objet retient le début des siennes (`first_joint`).

## Deux façons de déformer

| Méthode | Principe | Quand |
| --- | --- | --- |
| **Dans le vertex shader** | Un pipeline à part, avec un second vertex buffer pour les os et les poids | Pour commencer |
| **Dans un compute shader** | Écrit les sommets déformés dans un buffer, puis tout se dessine comme un mesh fixe | Quand il y a plusieurs passes : ombres, profondeur, sélection. La déformation n'est alors faite qu'une fois |

La seconde simplifie aussi le [dessin indirect](14-dessin-indirect.md), puisqu'il ne reste qu'un seul format de sommet. Elle attend l'arrivée du compute dans toolkit.

## Jouer et mélanger

1. Un composant `AnimationPlayer` : l'animation, le temps, la vitesse, la boucle.
2. **Le fondu** : pendant 0,2 seconde, échantillonner l'ancienne et la nouvelle animation, et mélanger position, rotation et échelle **avant** de calculer les matrices. Mélanger des matrices écrase le mesh.
3. Bien plus tard : un graphe d'animations, des masques par partie du corps, la cinématique inverse.

L'animation avance dans `Update`, avec le temps de la frame, sauf si le jeu en dépend, par exemple pour les coups d'un personnage. Elle va alors dans `FixedUpdate`.

## Pièges

- **L'ordre des articulations.** `JOINTS_0` donne un index dans `skin.joints`, pas un numéro de nœud. Garder la table du `skin`.
- **Des poids dont la somme n'est pas 1.** Les normaliser à la lecture, sinon le mesh gonfle ou rétrécit.
- **Les normales.** Les transformer par la même matrice mélangée. C'est exact tant que les os n'ont pas d'échelle différente par axe.
- **Le volume englobant.** Celui du mesh au repos ne couvre pas un bras levé. Pour le culling, prendre une sphère assez grande, calculée une fois sur toutes les animations.
- **Deux exemplaires du même personnage** partagent mesh et animations, jamais leur squelette.

## Fini quand

- **Tests** : avant la première clé, entre deux clés, après la dernière ; un squelette au repos laisse le mesh intact (les matrices valent l'identité).
- **Exemple** : deux exemplaires d'un modèle Khronos (`CesiumMan`, puis `Fox` et ses trois animations) à des moments différents, avec un fondu commandé par imgui.
