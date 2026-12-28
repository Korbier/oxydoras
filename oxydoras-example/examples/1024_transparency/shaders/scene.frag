#version 450
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_GOOGLE_include_directive : require

// Les fichiers du moteur, dans `oxydoras-core/shaders`. Ils déclarent eux-mêmes les matériaux, les textures et les lumières.
#define MATERIALS_BINDING 2
#include "material.glsl"
#define LIGHTING_BINDING 3
#include "lighting.glsl"

layout(location = 0) in vec3 world_position;
layout(location = 1) in vec3 world_normal;
layout(location = 2) flat in uint material_index;
layout(location = 3) in vec2 texture_position;
layout(location = 4) in vec4 world_tangent;

layout(location = 0) out vec4 pixel;

void main() {
    // Le matériau et ses textures, puis les lumières. La normale est déjà penchée par la normal map.
    Surface surface = read_surface(material_index, world_position, world_normal, world_tangent, texture_position);
    if (surface.opacity == 0.0) {
        discard; // un trou dans une découpe : ni couleur, ni profondeur
    }
    // Le pipeline transparent mélange avec ce qui est déjà dans l'image, selon la quatrième valeur. L'autre l'ignore.
    pixel = vec4(reflected_light(surface) + surface.emissive, surface.opacity);
}
