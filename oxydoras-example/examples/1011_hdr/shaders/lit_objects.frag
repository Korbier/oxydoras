#version 450

struct Material {
    vec3 base_color;
    float metallic;
    vec3 emissive;
    float roughness;
    uint base_color_texture;
};

struct Lamp {
    vec3 position;
    // Sa couleur, multipliée par sa puissance.
    vec3 light;
};

// Tous les matériaux du jeu.
layout(std430, set = 0, binding = 2) readonly buffer Materials {
    Material materials[];
};

layout(std430, set = 0, binding = 3) readonly buffer Lamps {
    Lamp lamps[];
};

layout(location = 0) in vec3 world_position;
layout(location = 1) in vec3 world_normal;
layout(location = 2) flat in uint material;

layout(location = 0) out vec4 pixel;

void main() {
    vec3 normal = normalize(world_normal);

    // Un peu de lumière partout, pour que les ombres ne soient pas noires.
    vec3 light = vec3(0.03);
    for (int index = 0; index < lamps.length(); index++) {
        vec3 to_lamp = lamps[index].position - world_position;
        // Deux fois plus loin, quatre fois moins de lumière. Tout près, elle dépasse largement 1.
        light += lamps[index].light * max(dot(normal, normalize(to_lamp)), 0.0) / dot(to_lamp, to_lamp);
    }

    // Rien n'est coupé ici : c'est le travail du tone mapping.
    Material surface = materials[material];
    pixel = vec4(surface.base_color * light + surface.emissive, 1.0);
}
