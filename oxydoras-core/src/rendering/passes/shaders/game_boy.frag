#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

/// Les quatre verts de l'écran, du plus sombre au plus clair.
const vec3 GREENS[4] = vec3[](vec3(15.0, 56.0, 15.0) / 255.0, vec3(48.0, 98.0, 48.0) / 255.0, vec3(139.0, 172.0, 15.0) / 255.0, vec3(155.0, 188.0, 15.0) / 255.0);

/// La trame de `pixel_art.frag`, en 2 sur 2.
const float ORDER[4] = float[](0.0, 2.0, 3.0, 1.0);

void main() {
    // L'écran avait 144 pixels de haut.
    vec2 size = vec2(textureSize(source, 0));
    float block_size = cell_size(size, 144.0);
    vec2 block = floor(place * size / block_size);
    vec3 color = vec3(0.0);
    for (int i = 0; i < 4; i++) {
        color += texture(source, (block + vec2(i % 2, i / 2) * 0.5 + 0.25) * block_size / size).rgb * 0.25;
    }

    float light = smoothstep(0.05, 0.95, brightness(to_eye(color)));
    ivec2 cell = ivec2(block) % 2;
    int shade = int(clamp(floor(light * 3.0 + (ORDER[cell.y * 2 + cell.x] + 0.5) / 4.0), 0.0, 3.0));
    // Une ligne un peu plus claire entre deux pixels, si la place le permet.
    vec2 inside = fract(place * size / block_size) * block_size;
    float gap = block_size >= 4.0 && min(inside.x, inside.y) < 1.0 ? 0.12 : 0.0;
    pixel = vec4(from_eye(mix(GREENS[shade], GREENS[3], gap)), 1.0);
}
