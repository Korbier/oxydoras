#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

/// Huit signes, du plus vide au plus plein : rien, « . », « : », « * », « o », « & », « @ » et « # ». Chacun fait 5 points sur 5, et chaque bit
/// d'un nombre dit si le point est allumé.
const int SIGNS[8] = int[](0, 4096, 65600, 332772, 15255086, 23385164, 13199452, 11512810);

void main() {
    // Environ 72 lignes de texte.
    vec2 size = vec2(textureSize(source, 0));
    float cell = cell_size(size, 72.0);
    vec2 block = floor(place * size / cell);
    vec3 color = vec3(0.0);
    for (int i = 0; i < 4; i++) {
        color += texture(source, (block + vec2(i % 2, i / 2) * 0.5 + 0.25) * cell / size).rgb * 0.25;
    }
    color = to_eye(color);
    // Même « # » laisse voir beaucoup de noir : l'image est éclaircie, pour rendre un peu de la lumière perdue.
    float light = min(brightness(color) * 1.4, 1.0);
    int sign_bits = SIGNS[int(clamp(light * 8.0, 0.0, 7.0))];

    // Le point du signe sous ce pixel. La première et la dernière colonne d'une case restent vides, pour séparer les lettres.
    ivec2 dot_place = ivec2(floor(fract(place * size / cell) * 6.0 - 0.5));
    bool is_inside = all(greaterThanEqual(dot_place, ivec2(0))) && all(lessThan(dot_place, ivec2(5)));
    // La première rangée d'un nombre est celle du bas.
    int bit = dot_place.x + 5 * (4 - dot_place.y);
    float lit = is_inside && ((sign_bits >> bit) & 1) == 1 ? 1.0 : 0.0;
    // La lettre porte la teinte, et son dessin porte la lumière.
    vec3 tint = color / max(max(color.r, max(color.g, color.b)), 0.001);
    pixel = vec4(from_eye(tint * lit * mix(0.55, 1.0, light)), 1.0);
}
