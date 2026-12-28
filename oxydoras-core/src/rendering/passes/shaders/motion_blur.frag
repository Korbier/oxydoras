#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;
layout(set = 0, binding = 1) uniform sampler2D depths;

layout(push_constant) uniform Settings {
    // De la place d'un point dans cette image à sa place dans la précédente.
    mat4 previous_from_current;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const int SAMPLES = 16;

// Étale l'image le long du chemin que chaque point a parcouru depuis l'image d'avant.
void main() {
    vec4 previous = previous_from_current * vec4(place * 2.0 - 1.0, texture(depths, place).r, 1.0);
    vec2 path = vec2(0.0);
    // Un point derrière la caméra d'avant n'avait pas de place dans l'image.
    if (previous.w > 0.0) {
        path = place - (previous.xy / previous.w * 0.5 + 0.5);
    }
    // Après un saut de caméra, tout l'écran serait une traînée.
    path *= min(1.0, 0.06 / max(length(path), 0.0001));

    vec3 sum = vec3(0.0);
    float shift = random(gl_FragCoord.xy);
    for (int i = 0; i < SAMPLES; i++) {
        sum += texture(source, place + path * ((float(i) + shift) / float(SAMPLES) - 0.5)).rgb;
    }
    pixel = vec4(sum / float(SAMPLES), 1.0);
}
