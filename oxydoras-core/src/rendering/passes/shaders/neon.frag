#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec2 step = cell_size(size, 720.0) / size;
    float line = smoothstep(0.1, 0.5, length(light_slope(source, place, step)));
    // Un second bord, mesuré de plus loin, fait la lueur autour du tube.
    float glow = smoothstep(0.1, 1.2, length(light_slope(source, place, step * 4.0)));
    // La teinte de l'objet, poussée à fond.
    vec3 color = to_eye(texture(source, place).rgb);
    float strongest = max(color.r, max(color.g, color.b)), weakest = min(color.r, min(color.g, color.b));
    vec3 tint = mix(vec3(0.2, 0.7, 1.0), (color - weakest) / max(strongest - weakest, 0.001), smoothstep(0.02, 0.12, strongest - weakest));
    pixel = vec4(from_eye(clamp(tint * (line + 0.45 * glow) + line * line * 0.35, 0.0, 1.0)) + vec3(0.002, 0.002, 0.008), 1.0);
}
