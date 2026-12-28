#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec2 aspect = vec2(size.x / size.y, 1.0);
    vec2 from_center = (place * 2.0 - 1.0) * aspect;
    // Le centre est agrandi, et les bords se serrent : on lit de plus en plus loin. Le coin de l'écran lit le coin de l'image.
    float radius = length(from_center) / length(aspect);
    vec2 seen = from_center * (0.45 + 0.55 * radius * radius);
    pixel = vec4(texture(source, seen / aspect * 0.5 + 0.5).rgb, 1.0);
}
