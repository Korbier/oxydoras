#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Un mur de lampes rondes, chacune de la couleur moyenne de sa case.
    vec2 size = vec2(textureSize(source, 0));
    float cell = cell_size(size, 90.0);
    vec2 block = floor(place * size / cell);
    vec3 color = vec3(0.0);
    for (int i = 0; i < 4; i++) {
        color += texture(source, (block + vec2(i % 2, i / 2) * 0.5 + 0.25) * cell / size).rgb * 0.25;
    }
    // La lampe, puis une faible lueur entre deux.
    float from_center = length(fract(place * size / cell) - 0.5);
    float lamp = smoothstep(0.46, 0.32, from_center);
    pixel = vec4(color * (lamp * 1.5 + 0.06), 1.0);
}
