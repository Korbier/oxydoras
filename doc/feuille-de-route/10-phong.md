# 10. Éclairage Phong

[Sommaire](README.md) · Précédent : [Chargement glTF](09-gltf.md) · Suivant : [Render graph](11-render-graph.md)

## But

Éclairer la scène avec un modèle simple à comprendre, en laissant la place à un modèle plus réaliste.

## Ce qu'on a déjà

- Un swapchain en sRGB : le GPU convertit lui-même. **Tous les calculs du shader se font donc en linéaire.**
- `MaterialData` et le tableau de textures de la [fiche 07](07-ressources-et-materiaux.md).

## Blinn-Phong

Trois termes s'additionnent :

| Terme | Ce qu'il représente | Dépend de |
| --- | --- | --- |
| Ambiant | La lumière qui a rebondi partout | Rien, une constante |
| Diffus | Une surface mate | L'angle entre la normale et la lumière |
| Spéculaire | Le reflet | L'angle entre la normale et le vecteur à mi-chemin entre la lumière et la caméra |

Ce vecteur à mi-chemin est l'apport de Blinn. Il coûte moins cher que le reflet de Phong, et il évite une coupure nette du reflet aux angles rasants.

```glsl
#version 460
#extension GL_EXT_nonuniform_qualifier : require

struct MaterialData {
    vec4 base_color;
    vec4 specular;
    uint base_color_texture;
    uint normal_texture;
    uint padding[2];
};

layout(set = 0, binding = 0) uniform Camera { mat4 clip_from_world; vec4 position; } camera;
layout(set = 0, binding = 2, std430) readonly buffer Materials { MaterialData materials[]; };
layout(set = 1, binding = 0) uniform sampler2D textures[];

layout(location = 0) in vec3 world_position;
layout(location = 1) in vec3 world_normal;
layout(location = 2) in vec2 uv;
layout(location = 3) flat in uint material_index;

layout(location = 0) out vec4 color;

const vec3 TO_LIGHT = normalize(vec3(0.3, 1.0, 0.5));
const vec3 LIGHT_COLOR = vec3(1.0);
const float AMBIENT = 0.05;

void main() {
    MaterialData material = materials[material_index];
    // nonuniformEXT : un même dessin indirect mélange plusieurs matériaux, donc plusieurs textures.
    vec4 base = material.base_color * texture(textures[nonuniformEXT(material.base_color_texture)], uv);

    vec3 normal = normalize(world_normal);
    vec3 to_camera = normalize(camera.position.xyz - world_position);
    vec3 halfway = normalize(TO_LIGHT + to_camera);

    float diffuse = max(dot(normal, TO_LIGHT), 0.0);
    // Sans le test sur diffuse, une face tournée dos à la lumière pourrait briller.
    float shininess = material.specular.w;
    float specular = diffuse > 0.0 ? pow(max(dot(normal, halfway), 0.0), shininess) * (shininess + 8.0) / 8.0 : 0.0;

    vec3 lit = base.rgb * (AMBIENT + diffuse * LIGHT_COLOR) + material.specular.rgb * specular * diffuse * LIGHT_COLOR;
    color = vec4(lit, base.a);
}
```

Le facteur `(shininess + 8) / 8` garde la même quantité de lumière réfléchie quelle que soit la brillance. Sans lui, un matériau très brillant paraît éteint, car son reflet est plus petit sans être plus intense.

## Venir de glTF

glTF décrit un métal ou un isolant, et sa rugosité. Phong attend une couleur diffuse, un reflet et une brillance. La conversion est approchée, mais donne un bon résultat :

```rust
/// glTF décrit un métal ou un isolant et sa rugosité. Phong veut une couleur diffuse, un reflet et une brillance.
pub fn phong_from_gltf(base_color: Vec4, metallic: f32, roughness: f32) -> MaterialData {
    let color = base_color.truncate();
    let diffuse = color * (1.0 - metallic);
    // 4 % : le reflet de presque tous les isolants. Un métal, lui, reflète sa propre couleur.
    let specular = Vec3::splat(0.04).lerp(color, metallic);
    // La correspondance usuelle entre la rugosité de glTF et l'exposant de Blinn-Phong.
    let alpha = (roughness * roughness).max(0.03);
    let shininess = 2.0 / (alpha * alpha) - 2.0;

    MaterialData {
        base_color: diffuse.extend(base_color.w),
        specular: specular.extend(shininess),
        base_color_texture: 0,
        normal_texture: 0,
        padding: [0; 2],
    }
}
```

**Mon conseil : garder aussi le métal et la rugosité dans les données du matériau.** Passer au PBR ne changera alors que `phong.frag`. Ce sera sans doute la suite la plus rentable, car les modèles glTF sont faits pour lui.

Avec une texture de métal et de rugosité, la conversion doit se faire par pixel, donc dans le shader.

## Les lumières

Un storage buffer dans le set 0, écrit à chaque frame depuis le snapshot, et une boucle dans le shader.

- **Directionnelle** (le soleil) : une direction, pas d'atténuation.
- **Ponctuelle** : `1 / distance²`, multiplié par une fenêtre qui atteint zéro à la portée. Sans portée, chaque lumière touche toute la scène.
- **Projecteur** : la précédente, avec un cône et un bord adouci.

Une boucle simple tient bien jusqu'à une vingtaine de lumières. Au-delà, il faut répartir les lumières dans une grille (« clustered forward »), ce qui demande du compute shader. Je ne ferais pas de rendu différé : il consomme beaucoup de bande passante, le point faible d'un GPU intégré.

## Les normal maps

- Une tangente par sommet, avec le signe de la bitangente dans `w`. Le fichier glTF les donne, ou MikkTSpace les calcule.
- Transformer la **tangente** par la matrice du modèle, et la **normale** par son inverse transposée.
- La texture est en `_UNORM`. En `_SRGB`, le relief paraît penché.

## Pièges

- **Oublier `normalize` dans le fragment shader.** L'interpolation entre trois normales raccourcit le vecteur.
- **`pow` avec une base négative** n'est pas défini en GLSL : garder le `max(.., 0.0)`.
- **Corriger le gamma à la main** alors que le swapchain est en sRGB : l'image devient délavée. L'exception est documentée dans `SwapChainSelector` : si aucun format sRGB n'est proposé, toolkit prend de l'`UNORM`, et le shader doit alors convertir. `SwapChain::format` le dit.
- **Des lumières trop fortes** saturent en blanc pur. C'est normal sans HDR, et réglé par le tone mapping de la [fiche 11](11-render-graph.md).

## Fini quand

- **Tests** : hors écran, une face tournée vers la lumière est plus claire qu'une face de biais, et une face opposée ne garde que l'ambiant.
- **Exemple `007`** : une rangée de sphères, de la plus rugueuse à la plus lisse, avec une lumière qui tourne et des curseurs imgui.
