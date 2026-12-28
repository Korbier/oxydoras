#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

/// La taille d'un point d'encre, entre deux centres, dans une image de 720 pixels de haut.
const float SPACING = 6.0;

/// La couverture d'une encre. Sa trame est tournée de `angle` : les quatre encres ne tombent pas l'une sur l'autre.
float ink(vec2 position, float angle, int channel, vec2 to_place) {
    mat2 turn = mat2(cos(angle), sin(angle), -sin(angle), cos(angle));
    vec2 cell = floor(turn * position / SPACING) + 0.5;
    vec2 center = transpose(turn) * (cell * SPACING);
    // Pas tout à fait plein, même pour du noir : il reste un peu de papier entre les points.
    vec3 missing = 0.9 - 0.9 * to_eye(texture(source, center * to_place).rgb);
    // Le noir remplace la part commune aux trois encres, mais surtout dans les ombres : ailleurs, il salirait l'image.
    float black = min(missing.r, min(missing.g, missing.b));
    black *= black;
    float amount = channel == 3 ? black : (missing[channel] - black) / max(1.0 - black, 0.001);
    // La surface du disque suit la quantité d'encre, donc son rayon suit la racine.
    float radius = sqrt(amount) * SPACING * 0.6;
    return smoothstep(radius + 0.7, radius - 0.7, distance(position, center)) * step(0.02, amount);
}

void main() {
    vec2 size = vec2(textureSize(source, 0));
    float scale = 720.0 / size.y;
    vec2 position = place * size * scale;
    vec2 to_place = 1.0 / (size * scale);
    // Cyan, magenta et jaune enlèvent le rouge, le vert et le bleu du papier. Le noir enlève tout. Les angles sont ceux des imprimeurs.
    vec3 paper = vec3(0.97, 0.95, 0.9);
    paper *= mix(vec3(1.0), vec3(0.1, 0.7, 0.9), ink(position, radians(15.0), 0, to_place));
    paper *= mix(vec3(1.0), vec3(0.9, 0.15, 0.5), ink(position, radians(75.0), 1, to_place));
    paper *= mix(vec3(1.0), vec3(1.0, 0.9, 0.1), ink(position, 0.0, 2, to_place));
    paper *= mix(vec3(1.0), vec3(0.1), ink(position, radians(45.0), 3, to_place));
    pixel = vec4(from_eye(paper), 1.0);
}
