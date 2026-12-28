#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Rien au milieu, puis de plus en plus sombre vers les coins.
    vec2 from_center = place * 2.0 - 1.0;
    float dark = smoothstep(0.3, 1.9, dot(from_center, from_center));
    pixel = vec4(texture(source, place).rgb * (1.0 - 0.85 * dark), 1.0);
}
