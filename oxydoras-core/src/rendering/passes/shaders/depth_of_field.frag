#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"
#include "depth.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;
layout(set = 0, binding = 1) uniform sampler2D depths;

layout(push_constant) uniform Settings {
    vec4 lens;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const int SAMPLES = 48;
/// Le flou le plus large, en fraction de la hauteur de l'image.
const float WIDEST = 0.014;

float distance_at(vec2 seen) {
    return distance_from_depth(texture(depths, seen).r, lens);
}

/// De 0, net, à 1, le plus flou.
float blur_at(float distance, float focus) {
    return clamp(abs(distance - focus) / distance * 1.5 - 0.1, 0.0, 1.0);
}

void main() {
    // La mise au point se fait sur ce qui est au milieu de l'écran, comme un appareil photo automatique.
    float focus = distance_at(vec2(0.5));
    for (int i = 0; i < 8; i++) {
        focus = min(focus, distance_at(vec2(0.5) + spiral(i, 8, 0.0) * 0.02));
    }

    float here = distance_at(place);
    float blur = blur_at(here, focus);
    vec2 size = vec2(textureSize(source, 0));
    vec2 radius = WIDEST * vec2(size.y / size.x, 1.0);
    vec3 sum = texture(source, place).rgb;
    float total = 1.0;
    for (int i = 0; i < SAMPLES; i++) {
        vec2 offset = spiral(i, SAMPLES, 0.0);
        vec2 seen = place + offset * radius;
        float there = distance_at(seen);
        float reach = blur_at(there, focus);
        // Un point flou s'étale sur ses voisins. S'il est derrière, il ne passe pas devant un objet net.
        reach = there > here ? min(reach, blur * 2.0) : reach;
        float weight = smoothstep(-0.1, 0.1, reach - length(offset));
        // Une lumière énorme garderait la forme de la spirale.
        sum += min(texture(source, seen).rgb, 20.0) * weight;
        total += weight;
    }
    pixel = vec4(sum / total, 1.0);
}
