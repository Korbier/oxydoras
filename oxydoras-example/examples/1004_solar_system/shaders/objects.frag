#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

// Le fichier du moteur, dans `oxydoras-core/shaders`. Il déclare lui-même les matériaux et les textures.
#define MATERIALS_BINDING 2
#include "material.glsl"

layout(location = 0) in float light;
layout(location = 1) flat in uint material;
layout(location = 2) in vec2 texture_position;

layout(location = 0) out vec4 pixel;

void main() {
    // Le reste du matériau attend une vraie lumière, avec des reflets : `read_surface` lirait tout.
    Material surface = materials[material];
    vec3 color = surface.base_color * read_texture(surface.base_color_texture, texture_position).rgb;
    pixel = vec4(color * light + surface.emissive, 1.0);
}
