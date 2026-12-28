#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Un peu plus contrasté que le simple gris, comme une pellicule.
    float light = brightness(to_eye(texture(source, place).rgb));
    pixel = vec4(from_eye(vec3(mix(light, smoothstep(0.0, 1.0, light), 0.6))), 1.0);
}
