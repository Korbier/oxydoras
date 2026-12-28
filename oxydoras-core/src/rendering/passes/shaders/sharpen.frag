#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Ce qui distingue un pixel de ses voisins, en plus fort.
    vec2 step = 1.0 / vec2(textureSize(source, 0));
    vec3 color = texture(source, place).rgb;
    vec3 around = 0.25 * (texture(source, place + vec2(step.x, 0.0)).rgb + texture(source, place - vec2(step.x, 0.0)).rgb + texture(source, place + vec2(0.0, step.y)).rgb + texture(source, place - vec2(0.0, step.y)).rgb);
    // Limité : un trait trop clair ou trop sombre entourerait les objets.
    pixel = vec4(max(color + clamp((color - around) * 1.2, -0.15, 0.15), 0.0), 1.0);
}
