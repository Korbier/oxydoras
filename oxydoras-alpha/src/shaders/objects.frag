#version 450
#extension GL_EXT_nonuniform_qualifier : require

struct Material {
    vec3 base_color;
    float metallic;
    vec3 emissive;
    float roughness;
    uint base_color_texture;
};

// Tous les matériaux du jeu.
layout(std430, set = 0, binding = 2) readonly buffer Materials {
    Material materials[];
};

// Toutes les textures du jeu. Leur nombre n'est pas connu ici.
layout(set = 1, binding = 0) uniform sampler2D textures[];

layout(location = 0) in float light;
layout(location = 1) flat in uint material;
layout(location = 2) in vec2 texture_position;

layout(location = 0) out vec4 pixel;

void main() {
    // `metallic` et `roughness` attendent une vraie lumière, avec des reflets.
    Material surface = materials[material];
    // `nonuniformEXT` : deux pixels voisins peuvent lire deux textures différentes. Un matériau sans texture en lit une blanche.
    vec3 color = surface.base_color * texture(textures[nonuniformEXT(surface.base_color_texture)], texture_position).rgb;
    pixel = vec4(color * light + surface.emissive, 1.0);
}
