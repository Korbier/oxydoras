#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

// Le fichier du moteur, dans `oxydoras-core/shaders`. Il déclare lui-même les matériaux et les textures.
#define MATERIALS_BINDING 2
#include "material.glsl"

struct Lamp {
    vec3 position;
    // Sa couleur, multipliée par sa puissance.
    vec3 light;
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
