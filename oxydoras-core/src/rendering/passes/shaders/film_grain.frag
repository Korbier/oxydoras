#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(push_constant) uniform Settings {
    // En secondes.
    float time;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec2 grain = floor(place * size / cell_size(size, 720.0));
    // Un nouveau grain 24 fois par seconde, comme au cinéma.
    float value = random(grain + mod(floor(time * 24.0), 289.0) * vec2(37.0, 17.0)) - 0.5;
    vec3 color = to_eye(texture(source, place).rgb);
    // Il se voit surtout dans les tons moyens : ni dans le noir, ni dans le blanc.
    float light = brightness(color);
    pixel = vec4(from_eye(color + value * mix(0.04, 0.22, 4.0 * light * (1.0 - light))), 1.0);
}
