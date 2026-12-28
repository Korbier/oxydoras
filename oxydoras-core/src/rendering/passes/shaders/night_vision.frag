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
    float cell = cell_size(size, 360.0);
    vec2 grain = floor(place * size / cell);
    // Une lumière faible très amplifiée, et le bruit avec elle.
    float light = brightness(texture(source, place).rgb);
    light = 1.0 - exp(-light * 7.0);
    light += (random(grain + mod(floor(time * 30.0), 289.0) * vec2(13.0, 41.0)) - 0.5) * 0.16;
    // Des lignes fines, puis le bord rond des jumelles.
    light *= 0.88 + 0.12 * cos(PI * grain.y);
    float from_center = length((place - 0.5) * vec2(size.x / size.y, 1.0));
    light *= 1.0 - smoothstep(0.42, 0.62, from_center);
    pixel = vec4(from_eye(max(light, 0.0) * vec3(0.25, 1.0, 0.35)), 1.0);
}
