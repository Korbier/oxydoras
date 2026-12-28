#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

// Le test ne lie aucune lumière : il ne se sert que de `mapped_normal`.
#define LIGHTING_BINDING 1
#include "lighting.glsl"

struct Material {
    vec3 base_color;
    float metallic;
    vec3 emissive;
    float roughness;
    uint base_color_texture;
    uint normal_map;
};

layout(std430, set = 0, binding = 0) readonly buffer Materials {
    Material materials[];
};

layout(set = 1, binding = 0) uniform sampler2D textures[];

layout(location = 0) in vec3 normal;
layout(location = 1) in vec4 tangent;
layout(location = 2) in vec2 texture_position;
layout(location = 3) flat in uint material_index;

layout(location = 0) out vec4 pixel;

void main() {
    vec3 texel = texture(textures[nonuniformEXT(materials[material_index].normal_map)], texture_position).rgb;
    // La normale, rangée comme dans une normal map, pour que le test la relise.
    pixel = vec4(mapped_normal(normal, tangent, texel) * (127.0 / 255.0) + 128.0 / 255.0, 1.0);
}
