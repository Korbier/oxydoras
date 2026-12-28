// Ce que plusieurs effets partagent. `#include "common.glsl"`, après `#extension GL_GOOGLE_include_directive : require`.

const float PI = 3.14159265;

/// Entre deux points d'une spirale : ils se répartissent alors sur tout le disque, sans dessiner de rayons. C'est ainsi que pousse un tournesol.
const float GOLDEN_ANGLE = 2.39996323;

/// L'œil voit mieux le vert que le rouge, et bien mieux que le bleu.
float brightness(vec3 color) {
    return dot(color, vec3(0.2, 0.7, 0.1));
}

/// Des valeurs régulières pour l'œil, qui distingue mieux les couleurs sombres. Pour choisir des seuils ou des paliers.
vec3 to_eye(vec3 color) {
    return pow(clamp(color, 0.0, 1.0), vec3(1.0 / 2.2));
}

/// L'inverse de `to_eye` : l'image écrite attend des couleurs linéaires.
vec3 from_eye(vec3 color) {
    return pow(max(color, 0.0), vec3(2.2));
}

/// La taille d'une case, pour en avoir environ `count` de haut dans l'image. Un nombre entier de pixels, pour qu'elles soient toutes pareilles.
float cell_size(vec2 size, float count) {
    return max(floor(size.y / count + 0.5), 1.0);
}

/// Un nombre entre 0 et 1, sans lien visible avec celui d'à côté, mais toujours le même pour une place donnée.
float random(vec2 position) {
    vec3 p = fract(vec3(position.xyx) * 0.1031);
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

/// Deux nombres d'un coup.
vec2 random2(vec2 position) {
    return vec2(random(position), random(position + 71.7));
}

/// Un hasard doux : les valeurs glissent de l'une à l'autre.
float noise(vec2 position) {
    vec2 corner = floor(position);
    vec2 inside = fract(position);
    inside = inside * inside * (3.0 - 2.0 * inside);
    float top = mix(random(corner), random(corner + vec2(1.0, 0.0)), inside.x);
    float bottom = mix(random(corner + vec2(0.0, 1.0)), random(corner + vec2(1.0, 1.0)), inside.x);
    return mix(top, bottom, inside.y);
}

/// Un point d'un disque de rayon 1. `index` va de 0 à `count` - 1, et `turn` fait tourner toute la spirale.
vec2 spiral(int index, int count, float turn) {
    float angle = float(index) * GOLDEN_ANGLE + turn;
    return sqrt((float(index) + 0.5) / float(count)) * vec2(cos(angle), sin(angle));
}

/// La force des bords : la différence de lumière entre les pixels voisins (filtre de Sobel). `step` est l'écart entre deux lectures.
vec2 light_slope(sampler2D image, vec2 place, vec2 step) {
    float light[9];
    for (int i = 0; i < 9; i++) {
        light[i] = brightness(to_eye(texture(image, place + vec2(i % 3 - 1, i / 3 - 1) * step).rgb));
    }
    float across = light[2] + 2.0 * light[5] + light[8] - light[0] - 2.0 * light[3] - light[6];
    float down = light[6] + 2.0 * light[7] + light[8] - light[0] - 2.0 * light[1] - light[2];
    return vec2(across, down);
}
