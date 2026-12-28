#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

#define MATERIALS_BINDING 0
#include "material.glsl"

layout(location = 0) in vec3 world_normal;
layout(location = 1) flat in uint material_index;

layout(location = 0) out vec4 pixel;

void main() {
    Surface surface = read_surface(material_index, vec3(0.0), world_normal, vec4(0.0), vec2(0.5));
    if (surface.opacity == 0.0) {
        discard;
    }
    // Blanc si la normale ne regarde pas la caméra : elle serait éclairée du mauvais côté.
    pixel = vec4(surface.normal.z > 0.0 ? surface.base_color : vec3(1.0), surface.opacity);
}
