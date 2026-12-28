#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const vec3 PALETTE[6] = vec3[](vec3(0.02, 0.0, 0.12), vec3(0.25, 0.0, 0.55), vec3(0.8, 0.1, 0.45), vec3(1.0, 0.45, 0.05), vec3(1.0, 0.85, 0.15), vec3(1.0, 1.0, 0.9));

void main() {
    // Le moteur ne connaît pas la température des objets : la lumière et le rouge en tiennent lieu.
    vec3 color = to_eye(texture(source, place).rgb);
    float heat = clamp(brightness(color) * 0.8 + (color.r - color.b) * 0.35, 0.0, 1.0) * 5.0;
    int index = min(int(heat), 4);
    pixel = vec4(from_eye(mix(PALETTE[index], PALETTE[index + 1], heat - float(index))), 1.0);
}
