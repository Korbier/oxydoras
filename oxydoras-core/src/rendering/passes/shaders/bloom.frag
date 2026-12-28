#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;
layout(set = 0, binding = 1) uniform sampler2D narrow_glow;
layout(set = 0, binding = 2) uniform sampler2D wide_glow;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Un halo serré et vif, plus un autre large et faible : une vraie lumière déborde des deux façons.
    vec3 glow = texture(narrow_glow, place).rgb * 0.35 + texture(wide_glow, place).rgb * 0.25;
    pixel = vec4(texture(source, place).rgb + glow, 1.0);
}
