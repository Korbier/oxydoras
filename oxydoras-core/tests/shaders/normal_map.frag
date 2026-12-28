#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

#define MATERIALS_BINDING 0
#include "material.glsl"

layout(location = 0) in vec3 normal;
layout(location = 1) in vec4 tangent;
layout(location = 2) in vec2 texture_position;
layout(location = 3) flat in uint material_index;

layout(location = 0) out vec4 pixel;

void main() {
    Surface surface = read_surface(material_index, vec3(0.0), normal, tangent, texture_position);
    // La normale, rangée comme dans une normal map, pour que le test la relise.
    pixel = vec4(surface.normal * (127.0 / 255.0) + 128.0 / 255.0, 1.0);
}
