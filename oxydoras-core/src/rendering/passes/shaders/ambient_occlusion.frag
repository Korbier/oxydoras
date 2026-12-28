#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"
#include "depth.glsl"

layout(set = 0, binding = 0) uniform sampler2D depths;

layout(push_constant) uniform Settings {
    vec4 lens;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const int SAMPLES = 16;
/// Jusqu'où un objet voisin compte, en mètres.
const float RADIUS = 0.8;

vec3 position_at(vec2 seen) {
    return position_from_depth(seen, texture(depths, seen).r, lens);
}

// Compte ce qui dépasse autour de chaque point : plus il y en a, moins la lumière ambiante y entre.
void main() {
    float depth = texture(depths, place).r;
    if (depth == 0.0) {
        pixel = vec4(1.0); // le ciel
        return;
    }
    vec3 position = position_from_depth(place, depth, lens);

    // Vers où la surface est tournée, d'après ses voisins. De chaque côté, le plus proche : l'autre est peut-être sur un autre objet.
    vec2 step = 1.0 / vec2(textureSize(depths, 0));
    vec3 left = position - position_at(place - vec2(step.x, 0.0)), right = position_at(place + vec2(step.x, 0.0)) - position;
    vec3 above = position - position_at(place - vec2(0.0, step.y)), below = position_at(place + vec2(0.0, step.y)) - position;
    vec3 across = abs(left.z) < abs(right.z) ? left : right;
    vec3 down = abs(above.z) < abs(below.z) ? above : below;
    vec3 normal = normalize(cross(across, down));
    normal = dot(normal, position) > 0.0 ? -normal : normal;

    // Un disque de `RADIUS` mètres, vu à cette distance. Limité tout près, où il couvrirait l'écran.
    vec2 radius = min(RADIUS / (2.0 * lens.xy * position.z), vec2(0.2));
    // La spirale tourne d'un pixel à l'autre, selon un motif de 4 sur 4 que la passe suivante efface.
    ivec2 cell = ivec2(gl_FragCoord.xy) % 4;
    float turn = float((cell.x * 4 + cell.y) * 7 % 16) / 16.0 * 2.0 * PI;
    float hidden = 0.0;
    for (int i = 0; i < SAMPLES; i++) {
        vec3 toward = position_at(place + spiral(i, SAMPLES, turn) * radius) - position;
        float distance = max(length(toward), 0.0001);
        // Seulement ce qui est au-dessus de la surface. Un objet trop loin devant ne cache rien.
        hidden += max(dot(toward / distance, normal) - 0.1, 0.0) * max(1.0 - distance / RADIUS, 0.0);
    }
    pixel = vec4(vec3(clamp(1.0 - 7.0 * hidden / float(SAMPLES), 0.0, 1.0)), 1.0);
}
