#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;
layout(set = 0, binding = 1) uniform sampler2D light;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

// Ajoute à l'image une lumière calculée à part.
void main() {
    pixel = vec4(texture(source, place).rgb + texture(light, place).rgb, 1.0);
}
