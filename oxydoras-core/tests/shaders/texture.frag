#version 450
#extension GL_EXT_nonuniform_qualifier : require

struct Material {
    vec3 base_color;
    float metallic;
    vec3 emissive;
    float roughness;
    uint base_color_texture;
};

layout(std430, set = 0, binding = 0) readonly buffer Materials {
    Material materials[];
};

layout(set = 1, binding = 0) uniform sampler2D textures[];

layout(location = 0) in vec2 texture_position;
layout(location = 1) flat in uint material_index;

layout(location = 0) out vec4 pixel;

void main() {
    Material material = materials[material_index];
    pixel = vec4(material.base_color * texture(textures[nonuniformEXT(material.base_color_texture)], texture_position).rgb, 1.0);
}
