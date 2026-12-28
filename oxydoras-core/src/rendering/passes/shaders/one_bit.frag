#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

/// La trame 4 x 4 de `pixel_art.frag`.
const float ORDER[16] = float[](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);

void main() {
    vec2 size = vec2(textureSize(source, 0));
    float block_size = cell_size(size, 360.0);
    vec2 block = floor(place * size / block_size);
    vec2 center = (block + 0.5) * block_size / size;
    ivec2 cell = ivec2(block) % 4;
    float light = brightness(to_eye(texture(source, center).rgb));
    float lit = step((ORDER[cell.y * 4 + cell.x] + 0.5) / 16.0, light);
    // Un trait clair autour des objets sombres : sans lui, ils se confondraient.
    float edge = length(light_slope(source, center, block_size / size));
    lit = edge > 0.5 ? step(light, 0.5) : lit;
    // Deux couleurs seulement, un seul bit par pixel : l'encre et l'écran d'un vieil ordinateur.
    pixel = vec4(from_eye(mix(vec3(0.2, 0.2, 0.17), vec3(0.9, 1.0, 1.0), lit)), 1.0);
}
