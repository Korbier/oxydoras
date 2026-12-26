#version 450

struct Material {
    vec3 base_color;
    float metallic;
    vec3 emissive;
    float roughness;
};

// Tous les matériaux du jeu.
layout(std430, set = 0, binding = 2) readonly buffer Materials {
    Material materials[];
};

layout(location = 0) in float light;
layout(location = 1) flat in uint material;

layout(location = 0) out vec4 pixel;

void main() {
    // `metallic` et `roughness` attendent une vraie lumière, avec des reflets.
    Material surface = materials[material];
    pixel = vec4(surface.base_color * light + surface.emissive, 1.0);
}
