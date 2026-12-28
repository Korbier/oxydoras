#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(push_constant) uniform Settings {
    // Entre deux lectures : horizontal pour une passe, vertical pour l'autre.
    vec2 step;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

// Un flou dans une seule direction. Deux passes, l'une horizontale et l'autre verticale, donnent un flou rond avec 26 lectures au lieu de 169.
void main() {
    vec3 sum = vec3(0.0);
    float total = 0.0;
    for (int i = -6; i <= 6; i++) {
        // La courbe en cloche de Gauss : le milieu compte le plus.
        float weight = exp(-float(i * i) / 12.0);
        sum += texture(source, place + float(i) * step).rgb * weight;
        total += weight;
    }
    pixel = vec4(sum / total, 1.0);
}
