#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

/// Le rayon d'un coup de pinceau, en pas de lecture.
const int RADIUS = 4;

// Le filtre de Kuwahara : regarder quatre carrés autour du pixel, et prendre la moyenne du plus uni. Les détails fondent, les bords restent nets.
void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec2 step = cell_size(size, 500.0) / size;
    float calmest = 1000.0;
    vec3 color = vec3(0.0);
    for (int corner = 0; corner < 4; corner++) {
        ivec2 start = ivec2(corner % 2, corner / 2) * RADIUS - RADIUS;
        vec3 sum = vec3(0.0), squares = vec3(0.0);
        for (int y = 0; y <= RADIUS; y++) {
            for (int x = 0; x <= RADIUS; x++) {
                vec3 seen = to_eye(texture(source, place + vec2(start + ivec2(x, y)) * step).rgb);
                sum += seen;
                squares += seen * seen;
            }
        }
        float count = float((RADIUS + 1) * (RADIUS + 1));
        vec3 mean = sum / count;
        // À quel point les couleurs du carré diffèrent entre elles.
        float disorder = dot(max(squares / count - mean * mean, 0.0), vec3(1.0));
        if (disorder < calmest) {
            calmest = disorder;
            color = mean;
        }
    }
    pixel = vec4(from_eye(clamp(mix(vec3(brightness(color)), color, 1.25), 0.0, 1.0)), 1.0);
}
