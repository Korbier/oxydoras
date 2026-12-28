#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const int GHOSTS = 5;
/// La place de chaque reflet, le long de la ligne qui passe par la lumière et par le centre. Négatif : de l'autre côté.
const float SCALES[GHOSTS] = float[](-1.6, -0.9, -0.45, 0.4, 1.7);
const vec3 TINTS[GHOSTS] = vec3[](vec3(0.3, 0.6, 1.0), vec3(0.4, 1.0, 0.5), vec3(1.0, 0.6, 0.2), vec3(0.8, 0.4, 1.0), vec3(1.0, 0.8, 0.5));

// Dans un vrai objectif, une lumière vive rebondit entre les lentilles, et chaque rebond en montre une copie plus ou moins grande.
void main() {
    vec2 from_center = place - 0.5;
    vec3 sum = vec3(0.0);
    for (int i = 0; i < GHOSTS; i++) {
        vec2 seen = from_center / SCALES[i] + 0.5;
        // Une copie s'efface vers les bords, au lieu d'être coupée net.
        float fade = 1.0 - smoothstep(0.2, 0.5, length(seen - 0.5));
        sum += min(texture(source, seen).rgb, 8.0) * TINTS[i] * fade * 0.06;
    }

    // Un anneau à distance fixe de la lumière, dont les couleurs se séparent.
    float aspect = float(textureSize(source, 0).x) / float(textureSize(source, 0).y);
    vec2 direction = normalize(from_center * vec2(aspect, 1.0) + 0.00001) / vec2(aspect, 1.0);
    for (int i = 0; i < 3; i++) {
        vec2 seen = place - direction * (0.38 + 0.015 * float(i));
        float fade = 1.0 - smoothstep(0.3, 0.6, length(seen - 0.5));
        sum[i] += min(texture(source, seen)[i], 8.0) * fade * 0.05;
    }
    pixel = vec4(sum, 1.0);
}
