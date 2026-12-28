#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec3 color = to_eye(texture(source, place).rgb);
    // Quatre paliers de lumière, comme quelques pots de peinture. La teinte ne change pas, seulement sa force.
    float light = max(color.r, max(color.g, color.b));
    float flat_light = (floor(light * 4.0) + 0.6) / 4.0;
    color *= min(flat_light, 1.0) / max(light, 0.001);
    // Des couleurs plus vives, puis le trait noir.
    color = mix(vec3(brightness(color)), color, 1.35);
    float edge = smoothstep(0.35, 0.6, length(light_slope(source, place, cell_size(size, 720.0) / size)));
    pixel = vec4(from_eye(clamp(color, 0.0, 1.0)) * (1.0 - edge), 1.0);
}
