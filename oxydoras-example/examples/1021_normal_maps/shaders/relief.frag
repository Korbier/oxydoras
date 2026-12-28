#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

// Le fichier du moteur, dans `oxydoras-core/shaders`. Il déclare lui-même le buffer des lumières.
#define LIGHTING_BINDING 3
#include "lighting.glsl"

struct Material {
    vec3 base_color;
    float metallic;
    vec3 emissive;
    float roughness;
    uint base_color_texture;
    uint normal_map;
};

// Tous les matériaux du jeu.
layout(std430, set = 0, binding = 2) readonly buffer Materials {
    Material materials[];
};

// Toutes les textures du jeu. Leur nombre n'est pas connu ici.
layout(set = 1, binding = 0) uniform sampler2D textures[];

layout(location = 0) in vec3 world_position;
layout(location = 1) in vec3 world_normal;
layout(location = 2) flat in uint material_index;
layout(location = 3) in vec2 texture_position;
layout(location = 4) in vec4 world_tangent;

layout(location = 0) out vec4 pixel;

void main() {
    Material material = materials[material_index];
    // `nonuniformEXT` : deux pixels voisins peuvent lire deux textures différentes. Un matériau sans texture en lit une blanche.
    vec3 base_color = material.base_color * texture(textures[nonuniformEXT(material.base_color_texture)], texture_position).rgb;

    // La normale du mesh, penchée par la texture. Un matériau sans normal map en lit une plate, qui ne change rien.
    vec3 texel = texture(textures[nonuniformEXT(material.normal_map)], texture_position).rgb;
    vec3 normal = mapped_normal(world_normal, world_tangent, texel);

    vec3 light = reflected_light(Surface(world_position, normal, base_color, material.metallic, material.roughness));
    pixel = vec4(light + material.emissive, 1.0);
}
