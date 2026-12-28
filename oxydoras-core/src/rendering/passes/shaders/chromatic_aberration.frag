#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const int STEPS = 9;

void main() {
    // Une lentille ne dévie pas toutes les couleurs autant. Le décalage grandit avec le carré de la distance au centre.
    vec2 from_center = place - 0.5;
    vec2 shift = from_center * dot(from_center, from_center) * 0.06;
    vec3 sum = vec3(0.0);
    vec3 total = vec3(0.0);
    // Du rouge au bleu en passant par le vert, au lieu de trois copies séparées : la frange est un petit arc-en-ciel.
    for (int i = 0; i < STEPS; i++) {
        float t = float(i) / float(STEPS - 1);
        vec3 weight = max(1.0 - abs(t - vec3(0.0, 0.5, 1.0)) * 2.0, 0.0);
        sum += texture(source, place + shift * (1.0 - 2.0 * t)).rgb * weight;
        total += weight;
    }
    pixel = vec4(sum / total, 1.0);
}
