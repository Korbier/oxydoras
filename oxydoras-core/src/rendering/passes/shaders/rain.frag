#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(push_constant) uniform Settings {
    // En secondes.
    float time;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

/// Une couche de gouttes qui coulent. Renvoie le décalage de la lecture en X et Y, en Z si une goutte est là, et en W son reflet.
vec4 drops(vec2 position, float speed) {
    // Des cases plus hautes que larges. Chaque colonne descend à son rythme.
    vec2 grid = vec2(1.0, 0.35);
    float column = floor(position.x * grid.x);
    position.y -= time * speed * (0.7 + 0.6 * random(vec2(column, 1.0)));
    position.y += random(vec2(column, 2.0)) * 10.0;
    vec2 cell = floor(position * grid);
    vec2 inside = fract(position * grid) - 0.5;
    // Une case sur deux est vide.
    vec2 chance = random2(cell);
    if (chance.x > 0.5) {
        return vec4(0.0);
    }
    // En mètres de vitre plutôt qu'en cases, pour que la goutte soit ronde. Elle est en bas de sa case, sa traînée au-dessus.
    vec2 center = vec2((chance.y - 0.5) * 0.5, 0.3);
    vec2 offset = (inside - center) / grid;
    float radius = 0.10 + 0.10 * chance.x;
    float drop = smoothstep(radius, radius * 0.6, length(offset * vec2(1.0, 0.8)));
    float trail = smoothstep(radius * 0.45, 0.0, abs(offset.x)) * smoothstep(-2.2, 0.0, offset.y) * step(offset.y, 0.0);
    // Une goutte est une petite lentille : elle montre l'image à l'envers.
    vec2 shift = -offset * drop * 0.8 - vec2(offset.x * trail * 0.25, 0.0);
    // Un point clair en haut à gauche, et un bord sombre en bas à droite : sans eux, elle disparaîtrait devant un mur uni.
    float shine = smoothstep(radius * 0.35, 0.0, length(offset + radius * vec2(0.3, 0.35))) - 0.6 * drop * smoothstep(0.0, radius, offset.x + offset.y);
    return vec4(shift, max(drop, trail * 0.6), shine);
}

void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec2 aspect = vec2(size.x / size.y, 1.0);
    vec2 position = place * aspect;
    vec4 near = drops(position * 6.0, 0.9);
    vec4 far = drops(position * 12.0 + 3.7, 0.7);
    vec2 shift = (near.xy + far.xy * 0.6) / aspect;
    float clear = clamp(near.z + far.z, 0.0, 1.0);

    // Derrière la buée, tout est un peu flou. Une goutte la nettoie.
    vec2 radius = 0.008 * (1.0 - clear) / aspect;
    vec3 sum = vec3(0.0);
    for (int i = 0; i < 20; i++) {
        sum += texture(source, place + shift + spiral(i, 20, 0.0) * radius).rgb / 20.0;
    }
    vec3 color = mix(sum * 0.85 + 0.015, sum, clear);
    pixel = vec4(max(color + color * 0.8 * (near.w + far.w) + 0.06 * max(near.w + far.w, 0.0), 0.0), 1.0);
}
