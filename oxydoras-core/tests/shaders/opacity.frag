#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

#define MATERIALS_BINDING 0
#include "material.glsl"

layout(location = 0) in vec2 texture_position;
layout(location = 1) flat in uint material_index;

layout(location = 0) out vec4 pixel;

void main() {
    pixel = vec4(vec3(read_surface(material_index, vec3(0.0), vec3(0.0, 0.0, 1.0), vec4(0.0), texture_position).opacity), 1.0);
}
