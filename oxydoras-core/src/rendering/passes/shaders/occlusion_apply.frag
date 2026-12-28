#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"
#include "depth.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;
layout(set = 0, binding = 1) uniform sampler2D occlusion;
layout(set = 0, binding = 2) uniform sampler2D depths;

layout(push_constant) uniform Settings {
    vec4 lens;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

// Lisse l'occlusion sur un carré de 4 sur 4, puis assombrit l'image.
void main() {
    float here = distance_from_depth(texture(depths, place).r, lens);
    vec2 step = 1.0 / vec2(textureSize(occlusion, 0));
    float sum = 0.0;
    float total = 0.0;
    for (int i = 0; i < 16; i++) {
        vec2 seen = place + (vec2(i % 4, i / 4) - 1.5) * step;
        // Un voisin à une autre distance est sur un autre objet : son ombre déborderait sur celui-ci.
        float gap = abs(distance_from_depth(texture(depths, seen).r, lens) - here) / here;
        float weight = max(1.0 - gap * 20.0, 0.0001);
        sum += texture(occlusion, seen).r * weight;
        total += weight;
    }
    pixel = vec4(texture(source, place).rgb * sum / total, 1.0);
}
