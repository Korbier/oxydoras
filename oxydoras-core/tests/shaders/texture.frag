#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

#define MATERIALS_BINDING 0
#include "material.glsl"

layout(location = 0) in vec2 texture_position;
layout(location = 1) flat in uint material_index;

layout(location = 0) out vec4 pixel;

void main() {
    Material material = materials[material_index];
    pixel = vec4(material.base_color * read_texture(material.base_color_texture, texture_position).rgb, 1.0);
}
