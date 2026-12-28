#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Une plaque de métal gravée : clair d'un côté de chaque bord, sombre de l'autre, comme éclairée d'en haut à gauche.
    vec2 size = vec2(textureSize(source, 0));
    vec2 slope = light_slope(source, place, cell_size(size, 720.0) / size);
    pixel = vec4(from_eye(vec3(0.5 + 0.35 * dot(slope, normalize(vec2(1.0, 1.0))))), 1.0);
}
