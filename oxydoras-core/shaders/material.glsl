// Les matériaux et les textures du moteur, à inclure dans un fragment shader.
//
//     #extension GL_EXT_nonuniform_qualifier : require
//     #extension GL_GOOGLE_include_directive : require
//     #define MATERIALS_BINDING 2
//     #include "material.glsl"
//
// Les deux viennent d'`oxydoras_core::rendering` : le buffer de `GpuMaterials`, dans le set 0, et le tableau de `GpuTextures`, dans le set 1. Pour
// d'autres numéros, définir aussi MATERIALS_SET ou TEXTURES_SET.
//
// `read_surface` lit tout le matériau d'un pixel. Un shader plus simple peut ne prendre que ce qu'il veut, avec `materials` et `read_texture`.
//
// Après une modification ici, recompiler tous les shaders qui incluent ce fichier.

#ifndef MATERIAL_GLSL
#define MATERIAL_GLSL

#ifndef MATERIALS_SET
#define MATERIALS_SET 0
#endif
#ifndef TEXTURES_SET
#define TEXTURES_SET 1
#endif

#include "surface.glsl"

// Même disposition que `MaterialData`, dans `gpu_materials.rs`. Les quatre `uint` avant `transparency` sont des places dans `textures`.
struct Material {
    vec3 base_color;
    float metallic;
    vec3 emissive;
    float roughness;
    uint base_color_texture;
    uint normal_map;
    uint surface_texture;
    uint emissive_texture;
    uint transparency;
    float transparency_value; // le seuil de la découpe, ou l'opacité du mélange
};

// Les valeurs de `transparency`.
const uint OPAQUE = 0;
const uint CUTOUT = 1;
const uint BLENDED = 2;

// Tous les matériaux du jeu.
layout(std430, set = MATERIALS_SET, binding = MATERIALS_BINDING) readonly buffer Materials {
    Material materials[];
};

// Toutes les textures du jeu. Leur nombre n'est pas connu ici.
layout(set = TEXTURES_SET, binding = 0) uniform sampler2D textures[];

// Un matériau à qui il manque une texture en lit une qui ne change rien : il n'y a pas de cas à part.
vec4 read_texture(uint index, vec2 uv) {
    // `nonuniformEXT` : deux pixels voisins peuvent lire deux textures différentes.
    return texture(textures[nonuniformEXT(index)], uv);
}

// La surface en un pixel, prête pour `reflected_light`, de `lighting.glsl`. `position`, `normal` et `tangent` sont dans le repère du monde. Sans
// tangente, donner `vec4(0.0)` : la normal map est alors sans effet.
//
// Après cet appel, `if (surface.opacity == 0.0) discard;` découpe les trous. Un pipeline transparent écrit aussi `surface.opacity` dans l'image.
Surface read_surface(uint material_index, vec3 position, vec3 normal, vec4 tangent, vec2 uv) {
    Material material = materials[material_index];
    vec3 orm = read_texture(material.surface_texture, uv).rgb; // occlusion, rugosité, métal

    Surface surface;
    surface.position = position;
    surface.normal = mapped_normal(normal, tangent, read_texture(material.normal_map, uv).rgb);
    // L'arrière d'une face regarde de l'autre côté. Il n'est dessiné que pour un matériau à deux faces.
    if (!gl_FrontFacing) {
        surface.normal = -surface.normal;
    }
    vec4 base_color = read_texture(material.base_color_texture, uv);
    surface.base_color = material.base_color * base_color.rgb;
    surface.metallic = material.metallic * orm.b;
    surface.roughness = material.roughness * orm.g;
    surface.occlusion = orm.r;
    surface.emissive = material.emissive * read_texture(material.emissive_texture, uv).rgb;
    surface.opacity = 1.0;
    if (material.transparency == CUTOUT) {
        surface.opacity = base_color.a < material.transparency_value ? 0.0 : 1.0;
    } else if (material.transparency == BLENDED) {
        surface.opacity = base_color.a * material.transparency_value;
    }
    return surface;
}

#endif
