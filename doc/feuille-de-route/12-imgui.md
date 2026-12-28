# 12. imgui

[Sommaire](README.md) · Précédent : [Render graph](11-render-graph.md) · Suivant : [Animation](13-animation.md)

> Fait en partie le 26 décembre 2026 : voir [J5](programme.md#j5--un-tableau-de-bord-fait) et les exemples `1012_debug_gui` à `1015_pass_switches`. Depuis, l'inspecteur règle aussi les lumières, et `loading_window` montre les chargements. Reste le panneau de la mémoire.

## But

Des panneaux pour observer et régler le moteur pendant qu'il tourne. C'est un outil de développement, pas l'interface du jeu.

## Ce qu'on a déjà

- `set_scissor_rect(offset, extent)`, prévu pour lui.
- `VkIndexType::VK_INDEX_TYPE_UINT16`, le format de ses indices.
- `VkPipelineColorBlendAttachmentState::with_blending()` pour la transparence, `VK_CULL_MODE_NONE` et l'absence de profondeur dans `PipelineDescription`.
- `push_constants`, pour l'échelle de l'écran.

Rien ne manque dans toolkit.

## Quel crate ?

| Crate | État en décembre 2026 | Avis |
| --- | --- | --- |
| `imgui` (imgui-rs) | 0.12, dernière version en mai 2024 | Stable, mais loin de l'imgui actuel |
| `dear-imgui-rs` | 0.24, publié le 10 décembre 2026, basé sur Dear ImGui 1.93 dans la 0.23 | **Mon choix** : suivi, avec les panneaux ancrables et un support winit 0.30 |
| Binding écrit à la main, comme pour VMA | | Beaucoup de travail pour un outil. À garder pour le plaisir |

`dear-imgui-rs` change vite : 0.23 et 0.24 ont trois semaines d'écart. La 0.24 demande Rust 1.97.1 au minimum. Figer la version exacte, et ne l'appeler que depuis `gui/`. Il compile du C++, comme `oxydoras-ext-vma` : rien de nouveau à installer.

**Ne pas prendre de renderer tout fait.** Ceux qui existent s'appuient sur `ash`, `wgpu` ou `glow`, pas sur notre binding. L'écrire demande quelques centaines de lignes, et c'est un excellent test pour toolkit.

## Trois morceaux

1. **Plateforme** : `dear-imgui-winit` transmet les événements, la taille et le curseur.
2. **Interface** : le code des panneaux, appelé pendant `Update`, avec accès au `World`.
3. **Rendu** : dessiner des triangles à partir de listes de sommets.

Entre les deux derniers, `dear-imgui-rs` fournit un `FrameSnapshot`, une copie `Send` de tout ce qu'il faut dessiner, obtenue avec `render_snapshot`. C'est exactement l'idée de la [fiche 05](05-snapshot.md) : il se range à côté du `RenderSnapshot`, et marchera tel quel avec un thread de rendu.

## Le rendu

À chaque frame :

1. Traiter les demandes de textures : créer, mettre à jour, détruire.
2. Copier sommets et indices dans l'arène de la frame ([fiche 06](06-renderer.md#les-données-par-frame)).
3. Pour chaque commande : régler le scissor, choisir la texture, appeler `draw_indexed` avec `vtx_offset` et `idx_offset`.

La passe écrit **directement dans le swapchain**, après le tone mapping, avec un chargement `LOAD` et non `CLEAR`.

### Les textures dynamiques

Depuis la version 1.92, Dear ImGui agrandit sa police à la demande. Il **demande** la création et la mise à jour de textures en cours de route, et attend une réponse. L'ancienne méthode, une seule image de police créée au démarrage, est dépassée. Pour un premier jet, envoyer la texture entière à chaque changement est acceptable : cela n'arrive que lorsqu'un nouveau caractère apparaît.

Pour afficher une image du moteur dans un panneau, comme la carte d'ombre, l'identifiant de texture d'imgui peut être directement **l'index dans le tableau bindless**.

### Les couleurs

C'est le piège classique. imgui donne des couleurs sRGB, et notre swapchain sRGB convertit une seconde fois. Résultat : une interface pâle, délavée. Il faut les ramener en linéaire dans le vertex shader :

```glsl
#version 460

layout(push_constant) uniform Screen { vec2 scale; vec2 translation; } screen;

layout(location = 0) in vec2 position;
layout(location = 1) in vec2 uv;
layout(location = 2) in vec4 color;

layout(location = 0) out vec2 out_uv;
layout(location = 1) out vec4 out_color;

// imgui donne des couleurs sRGB, et le swapchain sRGB attend des couleurs linéaires.
vec3 linear_from_srgb(vec3 srgb) {
    return mix(srgb / 12.92, pow((srgb + 0.055) / 1.055, vec3(2.4)), greaterThan(srgb, vec3(0.04045)));
}

void main() {
    out_uv = uv;
    out_color = vec4(linear_from_srgb(color.rgb), color.a);
    gl_Position = vec4(position * screen.scale + screen.translation, 0.0, 1.0);
}
```

La transparence sera tout de même un peu différente de la démo officielle, car le mélange se fait en linéaire. C'est sans importance pour un outil.

## Les entrées

Voir la [fiche 03](03-entrees.md#qui-reçoit-lévénement-) : imgui d'abord, le jeu ensuite. `io.want_capture_mouse()` et `io.want_capture_keyboard()` donnent la réponse.

Quand le curseur est capturé pour la caméra, ne plus rien envoyer à imgui : le pointeur invisible survolerait les panneaux.

## Les premiers panneaux

| Panneau | Contenu | Utile dès |
| --- | --- | --- |
| Performances | Durée des frames en courbe, temps CPU et GPU par étape | J5 |
| Mémoire | `heap_budgets`, textures en attente, places bindless prises | J8 |
| Scène | L'arbre des entités, avec leur `Transform` modifiable | J5 |
| Rendu | Curseurs de lumière, passes activables, budget de streaming | J6 |

Pour l'arbre des entités, un trait `Inspect` implémenté pour nos quelques composants suffit. L'inspection automatique de tous les types demanderait `bevy_reflect`, qu'on a laissé de côté.

## Pièges

- **Un scissor négatif.** Une fenêtre qui dépasse à gauche donne un rectangle avec un `x` négatif, que Vulkan interdit. Le ramener dans l'écran, et sauter la commande s'il est vide.
- **`vtx_offset`.** Les indices sont sur 16 bits. Déclarer `RENDERER_HAS_VTX_OFFSET` permet à une liste de dépasser 65 536 sommets. Sans ce drapeau, un grand tableau s'affiche mal.
- **Écran à 150 %.** Les coordonnées d'imgui sont en points, le scissor en pixels. Multiplier par `framebuffer_scale`.
- **Laisser imgui dans la version distribuée.** Une feature cargo `gui`, active par défaut, permet de l'enlever.

## Fini quand

- **Test** : un rectangle de couleur connue, dessiné hors écran, donne le bon pixel en sRGB.
- **Exemple** : la fenêtre de démonstration d'imgui s'affiche entière, y compris ses tableaux et ses images, avec les mêmes couleurs que la version officielle.
