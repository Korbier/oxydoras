#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;
layout(set = 0, binding = 1) uniform sampler2D depths;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

// Un trait là où la distance change d'un coup : le tour des objets, sans se laisser tromper par leurs textures.
void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec2 step = cell_size(size, 720.0) / size;
    float here = texture(depths, place).r;
    float sides[4] = float[](
        texture(depths, place + vec2(step.x, 0.0)).r, texture(depths, place - vec2(step.x, 0.0)).r,
        texture(depths, place + vec2(0.0, step.y)).r, texture(depths, place - vec2(0.0, step.y)).r
    );
    // Sur une surface plate, même vue de biais, la profondeur avance d'un pas régulier : un point est la moyenne de ses voisins, et la différence
    // est nulle.
    float across = abs(sides[0] + sides[1] - 2.0 * here);
    float down = abs(sides[2] + sides[3] - 2.0 * here);
    float nearest = max(max(max(sides[0], sides[1]), max(sides[2], sides[3])), max(here, 0.000001));
    float edge = smoothstep(0.03, 0.1, max(across, down) / nearest);
    pixel = vec4(texture(source, place).rgb * (1.0 - edge), 1.0);
}
