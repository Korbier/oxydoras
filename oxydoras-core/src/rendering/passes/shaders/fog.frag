#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"
#include "depth.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;
layout(set = 0, binding = 1) uniform sampler2D depths;

layout(push_constant) uniform Settings {
    vec4 lens;
    vec3 fog_color;
    // À cette distance, le brouillard cache presque les deux tiers de la lumière.
    float fog_distance;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    vec3 position = position_from_depth(place, texture(depths, place).r, lens);
    // En ligne droite depuis la caméra : sinon, le brouillard changerait quand elle tourne.
    float thickness = length(position) / fog_distance;
    float hidden = 1.0 - exp(-thickness * thickness);
    pixel = vec4(mix(texture(source, place).rgb, fog_color, hidden), 1.0);
}
