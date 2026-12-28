#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

/// Des traits parallèles, dans cette direction. 1 sur un trait, 0 entre deux.
float strokes(vec2 position, float angle) {
    vec2 direction = vec2(cos(angle), sin(angle));
    float across = dot(position, direction);
    float along = dot(position, vec2(-direction.y, direction.x));
    // Une main n'est jamais tout à fait droite, ni tout à fait régulière.
    across += (noise(vec2(along * 0.05, across * 0.1)) - 0.5) * 3.0;
    float line = 1.0 - smoothstep(0.8, 2.0, abs(mod(across, 6.0) - 3.0));
    return line * (0.6 + 0.4 * noise(vec2(along * 0.15, across)));
}

void main() {
    vec2 size = vec2(textureSize(source, 0));
    // Compté comme dans une image de 720 pixels de haut : les traits gardent la même épaisseur partout.
    vec2 position = place * size * 720.0 / size.y;
    float light = brightness(to_eye(texture(source, place).rgb));

    // Plus c'est sombre, plus il y a de couches de traits, chacune dans un autre sens.
    float ink = strokes(position, 0.8) * smoothstep(0.75, 0.45, light);
    ink = max(ink, strokes(position, 2.3) * smoothstep(0.5, 0.25, light));
    ink = max(ink, strokes(position, 0.1) * smoothstep(0.3, 0.1, light));
    float edge = smoothstep(0.12, 0.5, length(light_slope(source, place, cell_size(size, 720.0) / size)));
    ink = max(ink * 0.75, edge);

    vec3 paper = vec3(0.95, 0.93, 0.88) - 0.05 * noise(position * 0.8);
    pixel = vec4(from_eye(mix(paper, vec3(0.16, 0.16, 0.19), ink)), 1.0);
}
